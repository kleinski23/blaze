import bpy
from mathutils import Vector


def thumbnail(path, view=(4,-7,3.6)):
    scene = bpy.context.scene
    obj = bpy.context.object
    corners = [obj.matrix_world @ Vector(v) for v in obj.bound_box]
    center = sum(corners,Vector())/8
    bpy.ops.object.camera_add(location=center+Vector(view))
    cam = scene.camera = bpy.context.object
    cam.rotation_euler = (center-cam.location).to_track_quat('-Z','Y').to_euler()
    cam.data.type = 'ORTHO'
    bpy.context.view_layer.update()
    coords = [cam.matrix_world.inverted() @ v for v in corners]
    cam.data.ortho_scale = max(max(abs(v.x),abs(v.y)) for v in coords)*2.05
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 12
    scene.render.film_transparent = True
    scene.render.resolution_x = scene.render.resolution_y = 448
    scene.render.resolution_percentage = 100
    scene.world = bpy.data.worlds.new('Daylight')
    scene.world.color = (.85,.9,1)
    for pos,power in [((-3,-4,6),650),((3,3,5),430)]:
        bpy.ops.object.light_add(type='AREA',location=center+Vector(pos))
        lamp = bpy.context.object
        lamp.rotation_euler = (-Vector(pos)).to_track_quat('-Z','Y').to_euler()
        lamp.data.energy = power
        lamp.data.size = 4
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
