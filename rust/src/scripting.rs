use pyo3::exceptions::{PyRuntimeError, PyTypeError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use pyo3::IntoPyObject;
use rquickjs::Exception;
use rquickjs::{
    function::{Func, Rest},
    Ctx, Error as JSError, Persistent, Type, Value,
};

fn jserr_to_pyerr(e: JSError) -> PyErr {
    PyErr::new::<PyRuntimeError, _>(e.to_string())
}

fn pyerr_to_jserr(ctx: &Ctx<'_>, e: PyErr) -> JSError {
    let _ = Python::try_attach(|py| {
        e.print(py);
    });
    Exception::throw_message(ctx, "exception thrown from Python")
}

#[pyclass(unsendable)]
pub struct Interp {
    #[allow(unused)]
    rt: rquickjs::Runtime,
    ctx: rquickjs::Context,
}

#[pyclass(unsendable)]
//pub struct JSValue(Py<Interp>, Persistent<Value<'static>>);
pub struct JSValue(Persistent<Value<'static>>);

#[pymethods]
impl Interp {
    // fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
    //     for (_key, obj) in self.pyfuncs.iter() {
    //         visit.call(obj)?;
    //     }
    //     Ok(())
    // }
    //
    // fn __clear__(&mut self) {
    //     self.pyfuncs.clear();
    // }

    #[staticmethod]
    fn depends() -> Vec<&'static str> {
        vec![]
    }

    #[new]
    fn new(_py: Python) -> PyResult<Self> {
        let rt = rquickjs::Runtime::new().map_err(jserr_to_pyerr)?;
        let ctx = rquickjs::Context::full(&rt).map_err(jserr_to_pyerr)?;

        Ok(Interp { rt, ctx })
    }

    #[pyo3(signature = (**_kwargs))]
    fn inject(&mut self, _py: Python, _kwargs: Option<Bound<'_, PyDict>>) -> PyResult<()> {
        Ok(())
    }

    fn eval(&self, _py: Python, code: String) -> PyResult<JSValue> {
        self.ctx
            .with(|ctx| {
                let func = ctx.eval::<Value, _>(code)?;
                let saved = Persistent::save(&ctx, func);
                Ok(JSValue(saved))
            })
            .map_err(jserr_to_pyerr)
    }

    fn register(&mut self, _py: Python, name: String, func: Py<PyAny>) -> PyResult<()> {
        self.ctx
            .with(move |ctx| {
                let func = func;

                let do_call = move |ctx, rest| {
                    Python::try_attach(|py| do_call(ctx, py, rest, func.clone_ref(py)))
                        .expect("failed to attach to Python interpreter")
                };

                ctx.globals().set(name.clone(), Func::new(do_call))?;
                Ok(())
            })
            .map_err(jserr_to_pyerr)
    }
}

fn do_call<'js, 'py>(
    ctx: Ctx<'js>,
    py: Python<'py>,
    args: Rest<Value<'js>>,
    func: Py<PyAny>,
) -> rquickjs::Result<Persistent<Value<'static>>> {
    let mut pyargs = vec![];
    for arg in args.0 {
        let saved = value_to_py(&ctx, py, arg.clone())?;
        pyargs.push(saved);
    }

    let args_tuple = PyTuple::new(py, pyargs).map_err(|err| pyerr_to_jserr(&ctx, err))?;

    let obj = func
        .call(py, args_tuple, None)
        .map_err(|err| pyerr_to_jserr(&ctx, err))?;
    let val = pyobject_to_js(&ctx, obj.bind(py)).map_err(|err| pyerr_to_jserr(&ctx, err))?;
    Ok(Persistent::save(&ctx, val))
}

fn value_to_py<'js>(ctx: &Ctx<'js>, py: Python, val: Value<'js>) -> rquickjs::Result<Py<PyAny>> {
    match val.type_of() {
        Type::Undefined => Ok(py.None()),
        Type::Null => Ok(py.None()),
        Type::Bool => Ok(val
            .as_bool()
            .unwrap()
            .into_pyobject(py)
            .expect("bool conversion is infaillable")
            .to_owned() // pyo3 bug? bool returns Borrowed, but others return Bound
            .into_any()
            .unbind()),
        Type::Int => Ok(val
            .as_int()
            .unwrap()
            .into_pyobject(py)
            .expect("int conversion is infallable")
            .into_any()
            .unbind()),
        Type::Float => Ok(val
            .as_float()
            .unwrap()
            .into_pyobject(py)
            .expect("float conversion is infaillable")
            .into_any()
            .unbind()),
        Type::String => Ok(val
            .as_string()
            .unwrap()
            .to_string()
            .unwrap()
            .into_pyobject(py)
            .expect("string conversion is infallable")
            .into_any()
            .unbind()),
        Type::Function => {
            let func = JSValue(Persistent::save(&ctx, val));
            Ok(func
                .into_pyobject(py)
                .map_err(|err| pyerr_to_jserr(ctx, err))?
                .into_any()
                .unbind())
        }
        typ => {
            Err(Exception::throw_message(
                &ctx,
                &format!("invalid type returned from JavaScript function: {}", typ),
            ))
        }
    }
}

fn pyobject_to_js<'js>(ctx: &Ctx<'js>, obj: &Bound<'_, PyAny>) -> PyResult<Value<'js>> {
    if obj.is_none() {
        Ok(Value::new_null(ctx.clone()))
    } else {
        if let Ok(int) = obj.extract::<i32>() {
            Ok(Value::new_int(ctx.clone(), int))
        } else if let Ok(float) = obj.extract::<f64>() {
            Ok(Value::new_float(ctx.clone(), float))
        } else if let Ok(s) = obj.extract::<&str>() {
            Ok(rquickjs::String::from_str(ctx.clone(), s)
                .map_err(jserr_to_pyerr)?
                .into_value())
        } else {
            let typ = obj.get_type();
            let msg = format!("cannot convert Python object into JavaScript: {:?}", typ);
            Err(PyTypeError::new_err(msg))
        }
    }
}

#[pymethods]
impl JSValue {
    #[pyo3(signature = (*args))]
    fn __call__<'py>(&mut self, py: Python, args: &Bound<'py, PyTuple>) -> PyResult<Py<PyAny>> {
        self.call(py, args)
    }

    #[pyo3(signature = (*args))]
    fn call<'py>(&mut self, py: Python, args: &Bound<'py, PyTuple>) -> PyResult<Py<PyAny>> {
        let interp = args.get_item(0)?.extract::<PyRefMut<Interp>>()?;

        interp
            .ctx
            .with(|ctx| {
                let func = self.0.clone().restore(&ctx)?;
                let func = func.as_function().unwrap();

                let mut jsargs = vec![];
                for arg in args.iter().skip(1) {
                    jsargs
                        .push(pyobject_to_js(&ctx, &arg).map_err(|err| pyerr_to_jserr(&ctx, err))?);
                }

                let rest = Rest::from(jsargs);

                let res = func.call::<_, Value>((rest,))?;

                value_to_py(&ctx, py, res)
            })
            .map_err(jserr_to_pyerr)
    }
}
