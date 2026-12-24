"""Turn the farmer's ladder clip the right way round in an exported GLB, and check it.

The captured ladder take has its spine and head reversed but already reaches forward, so the
limbs keep their world rotations. rig-player.py runs this on every new model. Run on its own,
`python scripts/align_climb.py` only checks the model the game uses.
"""
import json
import struct
from functools import reduce
from math import cos, hypot, pi, sin
from pathlib import Path

CHAIN = ("Hips", "Spine", "Spine1", "Spine2", "Neck", "Head")
LIMBS = ("LeftShoulder", "RightShoulder", "LeftUpLeg", "RightUpLeg")
FLOAT = 5126  # glTF's code for 32-bit floats
# Rotations are x, y, z, w, as glTF stores them. The flip is half a turn about y.
IDENTITY, FLIP = (0, 0, 0, 1), (0, 1, 0, 0)


def multiply(p, q):
    (x, y, z, w), (a, b, c, d) = p, q
    return (w * a + x * d + y * c - z * b, w * b + y * d + z * a - x * c,
            w * c + z * d + x * b - y * a, w * d - x * a - y * b - z * c)


def inverse(q):
    x, y, z, w = q
    return -x, -y, -z, w


def dot(p, q):
    return sum(a * b for a, b in zip(p, q))


def align_climb(path, check_only=False):
    """Correct the `climb` clip of the GLB at `path`, or with `check_only` test it as it is.

    Raises without touching the file if the head would still turn away, snap between two frames
    or jump where the clip loops.
    """
    data = bytearray(path.read_bytes())
    end = 20 + struct.unpack_from("<I", data, 12)[0]
    model = json.loads(data[20:end])
    clip = next(a for a in model["animations"] if a["name"] == "climb")
    used = [s["output"] for a in model["animations"] for s in a["samplers"]]
    rest, outputs, starts = {}, {}, {}
    for channel in clip["channels"]:
        node = model["nodes"][channel["target"]["node"]]
        bone = node["name"].split(":")[-1]
        if channel["target"]["path"] == "rotation" and bone in CHAIN + LIMBS:
            outputs[bone] = clip["samplers"][channel["sampler"]]["output"]
            keys = model["accessors"][outputs[bone]]
            view = model["bufferViews"][keys["bufferView"]]
            assert keys["componentType"] == FLOAT, f"{bone} is not stored as floats"
            rest[bone] = node.get("rotation", IDENTITY)
            starts[bone] = end + 8 + view.get("byteOffset", 0) + keys.get("byteOffset", 0)
    frames = model["accessors"][outputs["Head"]]["count"]
    for bone, output in outputs.items():
        assert model["accessors"][output]["count"] == frames, f"{bone} has its own frame count"

    def read(bone, frame):
        return struct.unpack_from("<4f", data, starts[bone] + 16 * frame)

    def write(bone, frame, turn):
        assert used.count(outputs[bone]) == 1, f"{bone} shares its keys with another clip"
        # q and -q are the same turn. Stay on the last key's side, or the blend goes the long way.
        size = hypot(*turn)
        if frame and dot(read(bone, frame - 1), turn) < 0:
            size = -size
        struct.pack_into("<4f", data, starts[bone] + 16 * frame, *(v / size for v in turn))

    def head(frame):
        return reduce(multiply, (read(bone, frame) for bone in CHAIN))

    forward = reduce(multiply, (rest[bone] for bone in CHAIN))
    if not check_only and abs(dot(head(0), forward)) < 0.5:
        for frame in range(frames):
            parent = IDENTITY
            for bone in CHAIN:
                turn = multiply(read(bone, frame), FLIP)
                if bone != "Hips":
                    turn = multiply(inverse(FLIP), turn)
                # Share the slightly upward gaze between the neck and head.
                if bone == "Neck":
                    turn = rest[bone]
                if bone == "Head":
                    pitch = -0.09 + 0.015 * cos(4 * pi * frame / (frames - 1))
                    gaze = multiply((sin(pitch), 0, 0, cos(pitch)), forward)
                    turn = multiply(inverse(parent), gaze)
                write(bone, frame, turn)
                parent = multiply(parent, turn)
            for bone in LIMBS:
                write(bone, frame, multiply(inverse(FLIP), read(bone, frame)))

    for frame in range(frames):
        assert abs(dot(head(frame), forward)) > 0.98, f"Head turns away at frame {frame}"
        if frame:
            assert abs(dot(head(frame), head(frame - 1))) > 0.999, f"Head snaps at frame {frame}"
    assert abs(dot(head(0), head(frames - 1))) > 0.99999, "Head jumps where the climb loops"
    if not check_only:
        path.write_bytes(data)


if __name__ == "__main__":
    align_climb(Path(__file__).resolve().parents[1] / "assets/farm/supplier-rig.glb", True)
    print("The ladder clip is fine: the head stays aligned, nothing snaps and the loop closes.")
