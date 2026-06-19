'''
Control

Takes the raw inputs from Rust and converts them into more specific events.
* Unprojects from screen space to game space
* Checks for clicks on entities or poisitions
'''
from pyarts.game.camera import Camera
from pyarts.game.modestack import ModeStack
from pyarts.engine.map import Map
from pyarts.engine.entitymanager import EntityManager

from pyarts.container import component


@component
class Control(object):
    depends = ['modestack', 'map', 'camera', 'entitymanager']

    def inject(self, modestack: ModeStack, map: Map, camera: Camera, entitymanager: EntityManager):
        self.modestack = modestack
        self.map = map
        self.camera = camera
        self.entities = entitymanager

    def entities_at_point(self, x, y):
        ''' Ask the map for entities within 16 pixels of (x, y) '''
        return self.map.entities_in_rect(x - 16, y - 16, x + 16, y + 16)

    def entities_in_rect(self, x1, y1, x2, y2):
        ''' Ask the map for entities within a box '''
        return self.map.entities_in_rect(x1, y1, x2, y2)

    def mouse_move(self, x, y):
        self.modestack.mode.mouse_move(x, y)

    def left_click_box(self, x1: float, y1: float, x2: float, y2: float, add: bool):
        x1, y1 = self.camera.unproject((int(x1), int(y1)))
        x2, y2 = self.camera.unproject((int(x2), int(y2)))

        ents = self.entities_in_rect(x1, y1, x2, y2)
        
        if ents:
            self.modestack.mode.left_click_ents(ents, add, multiple=True)

    def left_click(self, x, y, add):
        x, y = self.camera.unproject((int(x), int(y)))
        
        ents = self.entities_at_point(x, y)
        
        if ents:
            self.modestack.mode.left_click_ents(ents, add, multiple=False)
        else:
            self.modestack.mode.left_click_pos(x, y, add)

    def right_click(self, x, y, add):
        x, y = self.camera.unproject((int(x), int(y)))
        ents = self.entities_at_point(x, y)
        self.modestack.mode.right_click(x, y, ents, add)

    def portrait_click(self, eid: int):
        # TODO - suppoprt L and R click, and shift click
        ents = [self.entities.get(eid)]
        self.modestack.mode.left_click_ents(ents, add=False, multiple=False)

    def ability_button(self, num, add):
        self.modestack.mode.ability(num, add)
