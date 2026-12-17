"""Repair the colour sheets of an imported Tripo model inside Blender.

Tripo lays its UV islands on black with no margin, so black creeps in along every seam once a
texture is filtered or shrunk, and its normal maps draw cracks across smooth skin. This trims
each island's fringe, grows the islands outward to fill the sheet and drops the normal map.
"""
import numpy as np

# Texels trimmed from each island's edge, where neighbouring parts bled into the bake.
FRINGE = 2


def coverage(obj, width, height):
    """Which texels the mesh's UV triangles actually use."""
    mesh = obj.data
    mesh.calc_loop_triangles()
    uv = mesh.uv_layers.active.data
    used = np.zeros((height, width), dtype=bool)
    for triangle in mesh.loop_triangles:
        corners = np.array([uv[loop].uv for loop in triangle.loops]) * (width, height)
        low = np.maximum(np.floor(corners.min(0)).astype(int), 0)
        high = np.minimum(np.ceil(corners.max(0)).astype(int) + 1, (width, height))
        if (high <= low).any():
            continue
        x, y = np.meshgrid(np.arange(low[0], high[0]) + 0.5, np.arange(low[1], high[1]) + 0.5)
        (ax, ay), (bx, by), (cx, cy) = corners
        area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        if abs(area) < 1e-9:
            continue
        first = ((bx - x) * (cy - y) - (by - y) * (cx - x)) / area
        second = ((cx - x) * (ay - y) - (cy - y) * (ax - x)) / area
        inside = (first >= -0.02) & (second >= -0.02) & (first + second <= 1.02)
        used[low[1]:high[1], low[0]:high[0]] |= inside
    return used


def shift(array, dy, dx):
    return np.roll(array, (dy, dx), (0, 1))


def grow(pixels, filled):
    """Spread colour from filled texels into the empty ones, a ring at a time."""
    while not filled.all():
        total = np.zeros_like(pixels)
        count = np.zeros(filled.shape, dtype=np.float32)
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            near = shift(filled, dy, dx)
            total += shift(pixels, dy, dx) * near[..., None]
            count += near
        ring = ~filled & (count > 0)
        if not ring.any():
            break
        pixels[ring] = total[ring] / count[ring][:, None]
        filled |= ring


def soften(pixels, radius):
    """A median over each neighbourhood: removes hatching and specks but keeps edges."""
    offsets = range(-radius, radius + 1)
    stack = np.stack([shift(pixels, dy, dx) for dy in offsets for dx in offsets])
    return np.median(stack, axis=0)


def clean(obj, radius=0):
    """Repair `obj`'s colour sheet, smoothing it by `radius` texels when it is noisy."""
    for material in obj.data.materials:
        tree = material.node_tree
        shader = tree.nodes["Principled BSDF"]
        for link in list(shader.inputs["Normal"].links):
            tree.links.remove(link)
        links = shader.inputs["Base Color"].links
        if not links or links[0].from_node.type != "TEX_IMAGE":
            continue
        image = links[0].from_node.image
        width, height = image.size
        data = np.empty(width * height * 4, dtype=np.float32)
        image.pixels.foreach_get(data)
        data = data.reshape(height, width, 4)
        pixels = data[..., :3].copy()
        used = coverage(obj, width, height)
        trimmed = used.copy()
        for _ in range(FRINGE):
            for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                trimmed &= shift(trimmed, dy, dx)
        grow(pixels, trimmed)
        if radius:
            pixels = soften(pixels, radius)
        data[..., :3] = pixels
        image.pixels.foreach_set(data.ravel())
        image.pack()
