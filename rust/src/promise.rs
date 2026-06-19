// /// Promises - Like Futures, but designed to work with Python
// use pyo3::prelude::*;
// use pyo3::IntoPyObject;
// use std::sync::mpsc;

// trait ExtractableValue: Send {
//     fn into_py(self: Box<Self>, py: Python<'_>) -> PyResult<Py<PyAny>>;
// }

// impl<T> ExtractableValue for T
// where
//     T: for<'py> IntoPyObject<'py> + Send + 'static,
// {
//     fn into_py(self: Box<Self>, py: Python<'_>) -> PyResult<Py<PyAny>> {
//         Ok(self
//             .into_pyobject_or_pyerr(py)?
//             .into_any()
//             .unbind())
//     }
// }

// type Extractable = Box<dyn ExtractableValue + Send + 'static>;

// enum PromiseInner {
//     Ready(Py<PyAny>),
//     Pending(mpsc::Receiver<Extractable>),
// }

// #[pyclass]
// pub struct Promise {
//     inner: PromiseInner,
// }

// #[pymethods]
// impl Promise {
//     fn get(&mut self, py: Python) -> PyResult<Py<PyAny>> {
//         match &self.inner {
//             PromiseInner::Ready(obj) => Ok(obj.clone_ref(py)),
//             PromiseInner::Pending(rx) => {
//                 match rx.try_recv() {
//                     Ok(extractable) => {
//                         let obj = extractable.into_py(py)?;
//                         self.inner = PromiseInner::Ready(obj.clone_ref(py));
//                         Ok(obj)
//                     }
//                     Err(mpsc::TryRecvError::Disconnected) => {
//                         // python error?
//                         panic!("promise didn't send a value");
//                     }
//                     Err(mpsc::TryRecvError::Empty) => Ok(py.None()),
//                 }
//             }
//         }
//     }
// }

// impl Promise {
//     pub fn new<F, T>(f: F) -> Promise
//     where
//         F: FnOnce() -> T + Send + 'static,
//         T: for<'py> IntoPyObject<'py> + Send + 'static,
//     {
//         let (tx, rx) = mpsc::channel();

//         std::thread::spawn(move || {
//             let extractable = f();
//             let _ = tx.send(Box::new(extractable) as Extractable);
//         });

//         Promise {
//             inner: PromiseInner::Pending(rx),
//         }
//     }
// }
