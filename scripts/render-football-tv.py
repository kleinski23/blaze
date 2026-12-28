"""The other way into a goal shown again: an old television on the referee's table. The match is on
its screen, the view goes back until the whole table shows, then comes in to the television and stays.
Run with Blender:

    blender -b --factory-startup --python-exit-code 1 -P scripts/render-football-tv.py

It writes `tv-wide.bin` and `tv-tall.bin`, packed as `render-football-camcorder.py` packs its own, and
takes `-- --quick <folder>` as that does.
"""
import importlib.util
import math
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

spec = importlib.util.spec_from_file_location("camcorder", Path(__file__).with_name("render-football-camcorder.py"))
kit = importlib.util.module_from_spec(spec)
spec.loader.exec_module(kit)
box, ease, material, plate, print_on, rounded, turned = (
    kit.box, kit.ease, kit.material, kit.plate, kit.print_on, kit.rounded, kit.turned)

# Name, size, the screen in hundredths, whether its dials are under it, and how wide or high the view
# is on the screen, at its furthest and at the end.
KINDS = [
    ("tv-wide", (960, 540), (720, 500), False, (6.95, 23.4, 11.2)),
    ("tv-tall", (540, 1170), (600, 760), True, (7.35, 25.5, 15.0)),
]
ROUND = 54


def dial(x, y, radius, chrome, black, white):
    plate([rounded(x - radius - 9, y - radius - 9, x + radius + 9, y + radius + 9, radius + 8.9)], 20, 0, 4, chrome)
    turned([(0, radius), (10, radius), (22, radius * 0.86), (30, radius * 0.8)], (x, y, 18), (1, 0), black)
    made = bpy.context.object
    # It was made lying along the front: stood up to face the room.
    spot = Vector((x / 100, -y / 100, 0.18))
    made.matrix_world = Matrix.Translation(spot) @ Matrix.Rotation(-math.pi / 2, 4, "Y") @ Matrix.Translation(-spot)
    plate([rounded(x - 3, y - radius * 0.72, x + 3, y - radius * 0.1, 2.9)], 51, 40, 1, white)
    for step in range(12):
        turn = math.tau * step / 12
        at = Vector((x + math.cos(turn) * (radius + 17), y + math.sin(turn) * (radius + 17)))
        plate([rounded(at.x - 2, at.y - 2, at.x + 2, at.y + 2, 1.9)], 15, 8, 0.5, black)


def television(screen, under):
    """Its front is at nothing in depth, and the top left of its screen across and up."""
    shell = material("shell", (0.74, 0.31, 0.012), 0, 0.28, 0.7)
    inner = material("inner", (0.50, 0.19, 0.008), 0, 0.4, 0.3)
    black = material("black", (0.012, 0.012, 0.013), 0, 0.35)
    silver = material("silver", (0.55, 0.55, 0.54), 0.8, 0.34)
    chrome = material("chrome", (0.8, 0.8, 0.8), 1, 0.12)
    white = material("white", (0.8, 0.79, 0.74), 0, 0.5)
    glass = material("glass", (0.006, 0.007, 0.008), 0, 0.06, 1)
    wide, high = screen
    right, bottom = (wide + 42, high + 232) if under else (wide + 214, high + 42)
    left, top = -42, -42
    # The case behind, and the lip round the front that leans in to the picture.
    box(((left - 40) / 100, -(bottom + 40) / 100, -5.6), ((right + 40) / 100, -(top - 40) / 100, -0.3), 0.75, shell, 12)
    plate([rounded(left - 62, top - 62, right + 62, bottom + 62, 104), rounded(left - 20, top - 20, right + 20, bottom + 20, 66)],
          62, -80, 17, shell)
    plate([rounded(left - 24, top - 24, right + 24, bottom + 24, 68), rounded(left, top, right, bottom, 54)], 30, -40, 10, inner)
    plate([rounded(-44, -44, wide + 44, high + 44, 62), rounded(-3, -3, wide + 3, high + 3, ROUND + 3)], 22, -30, 9, black)
    plate([rounded(-12, -12, wide + 12, high + 12, ROUND)], -2, -20, 0, glass)
    # The dials, a sieve to hear it through, and the switch.
    if under:
        plate([rounded(-42, high + 46, wide + 42, bottom, 30)], 10, -30, 5, silver)
        middle = high + 138
        dial(68, middle, 44, chrome, black, white)
        dial(214, middle, 44, chrome, black, white)
        for step in range(11):
            plate([rounded(312, middle - 58 + step * 11, 500, middle - 53 + step * 11, 2.4)], 13, 0, 1, black)
        dial(566, middle, 20, chrome, black, white)
    else:
        plate([rounded(wide + 46, -42, right, bottom, 30)], 10, -30, 5, silver)
        middle = wide + 130
        dial(middle, 54, 46, chrome, black, white)
        dial(middle, 196, 46, chrome, black, white)
        for step in range(14):
            plate([rounded(middle - 60, 292 + step * 9.5, middle + 60, 296.5 + step * 9.5, 2.2)], 13, 0, 1, black)
        dial(middle, 482, 20, chrome, black, white)
    # What it stands on, and its aerial.
    box(((left + 30) / 100, -(bottom + 118) / 100, -4.8), ((right - 30) / 100, -(bottom + 40) / 100, -0.5), 0.12, black)
    middle = (left + right) / 2
    turned([(0, 46), (16, 44), (30, 26)], (middle, top - 38, -300), (0, -1), black)
    for lean in (-0.85, 0.72):
        turned([(0, 5.5), (210, 5.0), (211, 3.4), (400, 3.0)], (middle, top - 60, -300), (lean, -0.62), chrome)
        way = Vector((lean, -0.62)).normalized() * 404
        turned([(-8, 1), (-5, 7), (0, 9), (5, 7), (8, 1)], (middle + way.x, top - 60 + way.y, -300), (1, 0), chrome)
    corners = [Vector((x / 100, -y / 100, 0.0)) for x, y in ((0, 0), (wide, 0), (wide, high), (0, high))]
    return corners, Vector((middle / 100, -(top + bottom) / 200, 0)), (left - 62) / 100, (right + 62) / 100, -(bottom + 118) / 100


def football(at, radius):
    white = material("leather", (0.82, 0.81, 0.77), 0, 0.42, 0.2)
    black = material("patch", (0.014, 0.014, 0.016), 0, 0.4, 0.2)
    seam = material("seam", (0.10, 0.10, 0.10), 0, 0.8)
    mesh = bpy.data.meshes.new("football")
    work = bmesh.new()
    bmesh.ops.create_icosphere(work, subdivisions=1, radius=1)
    bmesh.ops.bevel(work, geom=list(work.verts), offset=100 / 3, offset_type="PERCENT", affect="VERTICES", segments=1)
    for face in work.faces:
        face.material_index = 1 if len(face.verts) == 5 else 0
    for face in bmesh.ops.inset_individual(work, faces=list(work.faces), thickness=0.022)["faces"]:
        face.material_index = 2
    bmesh.ops.triangulate(work, faces=list(work.faces))
    bmesh.ops.subdivide_edges(work, edges=list(work.edges), cuts=5, use_grid_fill=True)
    for vertex in work.verts:
        looks = {face.material_index for face in vertex.link_faces}
        vertex.co = vertex.co.normalized() * radius * (0.985 if looks == {2} else 1)
    for face in work.faces:
        face.smooth = True
    work.to_mesh(mesh)
    for look in (white, black, seam):
        mesh.materials.append(look)
    made = bpy.data.objects.new("football", mesh)
    made.matrix_world = Matrix.Translation(at) @ Matrix.Rotation(0.5, 4, (0.4, 1, 0.2))
    bpy.context.collection.objects.link(made)


def upright(profile, at, look):
    """Something round standing on the table: (how high, radius)."""
    return turned([(up * 100, radius * 100) for up, radius in profile], (at[0] * 100, -at[1] * 100, at[2] * 100), (0, -1), look)


def laid(made, at, turn):
    """Something made flat facing the room, laid on the table and turned."""
    place = Matrix.Translation(at) @ Matrix.Rotation(turn, 4, "Y") @ Matrix.Rotation(-math.pi / 2, 4, "X")
    bpy.context.view_layer.update()
    for each in made:
        each.matrix_world = place @ each.matrix_world


def making(build):
    before = set(bpy.data.objects)
    build()
    return set(bpy.data.objects) - before


def table(left, right, foot, under):
    """The referee's table, with what a match needs on it."""
    top = material("top", (0.66, 0.62, 0.52), 0, 0.5, grain=0.02)
    steel = material("steel", (0.45, 0.46, 0.47), 1, 0.3)
    gold = material("gold", (0.85, 0.52, 0.12), 1, 0.2)
    base = material("base", (0.045, 0.02, 0.01), 0, 0.3, 0.5)
    red = material("red", (0.60, 0.02, 0.012), 0, 0.35, 0.3)
    yellow = material("yellow", (0.86, 0.55, 0.02), 0, 0.45)
    paper = material("paper", (0.80, 0.79, 0.74), 0, 0.7)
    wood = material("wood", (0.22, 0.10, 0.04), 0, 0.5)
    ink = material("ink", (0.02, 0.035, 0.12), 0, 0.6)
    orange = material("orange", (0.85, 0.16, 0.01), 0, 0.45)
    green = material("green", (0.03, 0.22, 0.10), 0, 0.3, 0.4)
    ends = (left - 9, right + 9) if not under else (left - 4, right + 4)
    front = 6.2
    box((ends[0], foot - 0.34, -8.5), (ends[1], foot, front), 0.12, top)
    box((ends[0] - 0.05, foot - 0.42, -8.55), (ends[1] + 0.05, foot - 0.10, front + 0.05), 0.1, steel)
    for x in (ends[0] + 1.2, ends[1] - 1.2):
        for z in (-7.4, front - 1.0):
            upright([(0, 0.2), (20, 0.2)], (x, foot - 20.3, z), steel)
    lift = foot + 0.01

    def cup(at, size):
        upright([(up * size, wide * size) for up, wide in ((0, 0.86), (0.5, 0.86), (0.56, 0.70))], at, base)
        shape = ((0.56, 0.5), (0.66, 0.42), (0.9, 0.16), (1.25, 0.13), (1.4, 0.24), (1.5, 0.3), (1.75, 0.72), (2.2, 0.92),
                 (2.8, 0.98), (3.3, 1.04), (3.36, 1.02), (3.3, 0.96), (2.4, 0.86))
        upright([(up * size, wide * size) for up, wide in shape], at, gold)
        for way in (-1, 1):
            bpy.ops.mesh.primitive_torus_add(major_radius=0.52 * size, minor_radius=0.075 * size, major_segments=48,
                                             location=(at[0] + way * 1.05 * size, at[1] + 2.6 * size, at[2]))
            bpy.context.object.data.materials.append(gold)
            bpy.ops.object.shade_smooth()

    def cards():
        box((0, 0, 0), (1.05, 1.5, 0.03), 0.012, yellow, 2)
        box((0.7, -0.35, 0.03), (1.75, 1.15, 0.06), 0.012, red, 2).rotation_euler.z = -0.35

    def board():
        box((0, 0, 0), (2.9, 3.9, 0.08), 0.03, wood, 3)
        box((0.18, 0.15, 0.08), (2.72, 3.55, 0.10), 0.005, paper, 1)
        box((0.95, 3.5, 0.08), (1.95, 3.95, 0.24), 0.06, steel, 3)
        for low, high in (((0.4, 0.4), (2.5, 0.43)), ((0.4, 3.2), (2.5, 3.23)), ((0.4, 0.4), (0.43, 3.23)),
                          ((2.47, 0.4), (2.5, 3.23)), ((0.4, 1.8), (2.5, 1.83))):
            box((*low, 0.10), (*high, 0.105), 0.001, ink, 1)
        for mark, x, y in (("O", 0.7, 0.8), ("O", 1.7, 0.7), ("O", 1.2, 1.3), ("X", 0.8, 2.3), ("X", 1.9, 2.1), ("X", 1.4, 2.7)):
            print_on(mark, (x, y, 0.1), 0.42, ink if mark == "O" else red)

    def watch():
        plate([rounded(-52, -52, 52, 52, 51.9)], 24, 0, 6, steel)
        plate([rounded(-42, -42, 42, 42, 41.9)], 26, 10, 1, paper)
        plate([rounded(-9, -76, 9, -48, 5)], 18, 4, 3, steel)
        for turn in range(12):
            angle = math.tau * turn / 12
            x, y = math.cos(angle) * 34, math.sin(angle) * 34
            plate([rounded(x - 2, y - 2, x + 2, y + 2, 1.9)], 27, 20, 0, ink)
        plate([rounded(-1.6, -30, 1.6, 4, 1.5)], 28, 20, 0, red)

    def whistle():
        plate([rounded(-34, -34, 34, 34, 33.9)], 42, 0, 7, red)
        plate([rounded(-10, -34, 92, -8, 5)], 38, 4, 6, red)
        plate([rounded(18, -36, 34, -20, 3)], 40, 10, 1, ink)

    def cord(points, look):
        curve = bpy.data.curves.new("cord", "CURVE")
        curve.dimensions = "3D"
        curve.bevel_depth = 0.055
        spline = curve.splines.new("NURBS")
        spline.points.add(len(points) - 1)
        for point, (x, z) in zip(spline.points, points):
            point.co = (x, lift + 0.06, z, 1)
        spline.use_endpoint_u, spline.order_u = True, 4
        curve.materials.append(look)
        bpy.context.collection.objects.link(bpy.data.objects.new("cord", curve))

    if under:
        spots = {"cup": ((left + 0.6, lift, 2.9), 0.62), "ball": ((right - 0.9, foot + 1.25, 3.6), 1.25)}
        cards_at, board_at, watch_at, whistle_at = (3.2, 4.9), None, (4.9, 3.3), (1.9, 3.6)
    else:
        spots = {"cup": ((left - 3.6, lift, -0.6), 1.35), "ball": ((right + 2.7, foot + 1.7, 0.6), 1.7)}
        cards_at, board_at, watch_at, whistle_at = (5.4, 4.4), (left - 3.4, 5.4), (8.4, 3.5), (3.0, 3.6)
    cup(*spots["cup"])
    football(*spots["ball"])
    laid(making(cards), (cards_at[0], lift, cards_at[1]), 0.25)
    laid(making(watch), (watch_at[0], lift, watch_at[1]), -0.4)
    laid(making(whistle), (whistle_at[0], lift, whistle_at[1]), 0.5)
    x, z = whistle_at
    cord([(x - 0.3, z), (x - 1.2, z + 0.4), (x - 2.0, z - 0.4), (x - 1.5, z - 1.5), (x - 0.2, z - 1.6), (x + 0.3, z - 0.9),
          (x - 0.6, z - 0.5), (x - 0.4, z)], ink)
    if board_at:
        laid(making(board), (board_at[0], lift, board_at[1]), 0.18)
        at = (right + 5.6, lift, -1.6)
        upright([(0, 0.78), (0.1, 0.85), (2.6, 0.85), (3.0, 0.72), (3.1, 0.6)], at, green)
        upright([(3.05, 0.62), (3.5, 0.62), (3.6, 0.3), (3.9, 0.2), (4.1, 0.2)], at, paper)
        for step in range(3):
            upright([(0, 1.05), (0.12, 1.05), (0.14, 0.72), (1.35, 0.3), (1.36, 0.22)], (right + 5.4, lift + step * 0.24, 3.4), orange)


def render(name, size, screen, under, across, folder):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    corners, middle, left, right, foot = television(screen, under)
    table(left, right, foot, under)
    before = set(bpy.data.objects)
    kit.far_off(hills=17)
    bpy.context.view_layer.update()
    # Behind it, from where the camcorder's is.
    turn = Matrix.Translation((0, 6, 0)) @ Matrix.Rotation(-math.pi / 2, 4, "Y")
    for made in set(bpy.data.objects) - before:
        made.matrix_world = turn @ made.matrix_world
    scene = kit.shoot(((-9, 14, 15), (3, -3, 0), 9, 5200), ((18, 9, 12), (4, -3, 0), 10, 1900))
    sight = sum(corners, Vector()) / 4
    near, far, stay = (reach / 2 / math.tan(kit.FIELD / 2) for reach in across)
    # At the end, the screen in the middle where the window is narrow, and all of it where not.
    rest = Vector((sight.x, sight.y - 1.2, 0)) if under else Vector((sight.x * 0.45 + middle.x * 0.55, sight.y, 0))
    whole = middle + (Vector((0, -1.0, 0)) if under else Vector((0.3, -0.35, 0)))

    def view(share):
        back, come = ease(share / 0.46), ease((share - 0.5) / 0.5)
        away = math.exp(math.log(near) * (1 - back) + math.log(far) * back)
        away = math.exp(math.log(away) * (1 - come) + math.log(stay) * come)
        spot = sight.lerp(whole, back).lerp(rest, come)
        lean = back * (1 - come)
        around, up = math.radians(-13 * lean), math.radians(12 * lean)
        way = Vector((math.cos(up) * math.sin(around), math.sin(up), math.cos(up) * math.cos(around)))
        side = Vector((0, 1, 0)).cross(way).normalized()
        facing = Matrix((side, way.cross(side), way)).transposed().to_4x4()
        return Matrix.Translation(spot + way * away) @ facing, away

    kit.film(name, size, scene, corners, view, folder, stays=True, round=[ROUND / screen[0], ROUND / screen[1]])


if __name__ == "__main__":
    kit.render_all(KINDS, render)
