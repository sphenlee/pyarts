'''
Scripting

Various functions that get exposed to Lua
'''

#from .. import lua

from pyarts.container import component
from pyarts.log import info, error

from pyarts.engine.actions import ConstructAction

from yarts import Interp
component(Interp)


class JSFunction:
    def __init__(self, interp, inner):
        self.interp = interp
        self.inner = inner

    def call(self, *args):
        try:
            return self.inner.call(self.interp, *args)
        except RuntimeError as re:
            error(f'error from JS: {re}')

    def __call__(self, *args):
        self.call(*args)


@component
class Scripting(object):
    depends = ['interp', 'engine', 'entitymanager', 'datasrc', 'gamelog']

    def __init__(self):
        pass

    def inject(self, interp, engine, entitymanager, datasrc, gamelog):
        self.interp = interp
        self.eng = engine
        self.entities = entitymanager
        self.datasrc = datasrc
        self.gamelog = gamelog

        self.setup()

    def code(self, code):
        if isinstance(code, list):
            code = '\n'.join(code)
            #return JSFunction(self.interp, self.interp.eval(code))
            return self.interp.eval(code)
        elif isinstance(code, str):
            return JSFunction(self.interp, self.interp.eval(code))
        #elif isinstance(code, dict):
        #    return self.get_func(code['file'], code['function'])
        else:
            raise ValueError('js code must be string, list or dict')

    # def get_func(self, file, func):
    #     if file in self.codecache:
    #         return self.lua.getglobal(func)
    #     else:
    #         code = open(self.datasrc.getresource(file)).read()
    #         self.lua.dostring(code)
    #         self.codecache.add(file)
    #         return self.get_func(file, func)

    # ________________________________________________________
    # functions exported to Lua from here

    def print_(self, *args):
        ''' Simulate Lua's print which tab separates args '''
        print('\t'.join(str(a) for a in args))

    def log(self, msg, *args):
        '''
        Print a message to the console log
        '''
        info(msg, *args)

    def display(self, msg, *args):
        formatted = msg.format(*args)
        self.gamelog.log(formatted)

    def create_entity(self, tid, protoname):
        team = self.eng.getteam(tid)
        proto = team.getproto(protoname)
        ent = self.entities.create(proto)

        return ent.eid

    def place_entity(self, eid, x, y):
        info('placing %d at (%d, %d)' % (eid, x, y))
        ent = self.entities.get(eid)
        ent.locator.place(x, y)

    def place_entity_near(self, eid, me):
        info('placing %d near %d' % (eid, me))
        ent = self.entities.get(eid)
        meent = self.entities.get(me)

        x, y = meent.locator.pos()

        ent.locator.place(x + meent.locator.r, y)

    def write_variable(self, eid, var, op, val):
        info('write variable', eid, op, val)
        ent = self.entities.get(eid)
        if ent.has('variables'):
            if op == 'set':
                ent.variables[var] = int(val)
            elif op == 'add':
                ent.variables[var] += int(val)

    def construct(self, me, protoname, oncomplete=None):
        ent = self.entities.get(me)
        proto = ent.team.getproto(protoname)

        ent.actions.now(ConstructAction(proto, JSFunction(self.interp, oncomplete)))

    def create_town(self, founder, race, initial_resources={}):
        ent = self.entities.get(founder)
        town = ent.team.create_town(ent, race, initial_resources)
        self.gamelog.log(f'You have founded a new town: {town.name}')
        return town.twid

    def destroy(self, eid):
        info('destroying ', eid)
        self.entities.destroy(eid)

    # _____________________________________________________________

    def setup(self):
        self.interp.register('log', self.log)
        self.interp.register('print', self.print_)
        self.interp.register('create_entity', self.create_entity)
        self.interp.register('place_entity', self.place_entity)
        self.interp.register('place_entity_near', self.place_entity_near)
        # self.interp.register('write_variable', self.write_variable)
        # self.interp.register('destroy', self.destroy)
        self.interp.register('construct', self.construct)
        # self.interp.register('create_town', self.create_town)
        self.interp.register('display', self.display)

    def runmain(self):
        main = self.datasrc.getresource('main.js')

        with open(main) as fp:
            self.interp.eval(fp.read())
