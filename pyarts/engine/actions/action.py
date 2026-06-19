'''
Action

Abstract base class for all actions
'''
from pyarts.engine.entity import Entity

class Action(object):
    ent: Entity

    def done(self):
        self.stop()
        self.ent.actions.done(self)

    def start(self):
        pass

    def suspend(self):
        pass

    def stop(self):
        pass

    def step(self):
        raise NotImplementedError()

    def interruptible(self):
        return True
