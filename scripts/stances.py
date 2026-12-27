"""How the villagers stand about: each has a stance of their own, breathing and shifting their weight.

Posed like the moves in football.py, in the same metres around the same 1.94 m figure facing -y.
Used by model-people.py. A villager's `stance` in cast.json names one; everyone can play `wave` and `stroll`.
"""
from math import cos, pi, sin

from football import Figure, bake, both, feet, forget, hands, plain, posed

HANGING = dict(left_hand=("chest", (0.285, -0.02, 0.915)), right_hand=("chest", (-0.285, -0.02, 0.915)))
# A fist on the hip: held against the hips, so it stays there as they sway.
LEFT_HIP = dict(left_hand=("hips", (0.215, -0.03, 1.02)), left_elbow=(0.75, 1, -0.1), left_palm=(-0.4, 0.6, 0.4), left_curl=60)
RIGHT_HIP = dict(right_hand=("hips", (-0.215, -0.03, 1.02)), right_elbow=(-0.75, 1, -0.1), right_palm=(0.4, 0.6, 0.4), right_curl=60)


def easy(side=0.0, breath=0.0, look=0.0, nod=0.0, back=0.0, stoop=0.0, **more):
    """Standing with the weight `side` to their left, looking `look` that way."""
    lean = 4.5 * side
    return plain(**{**dict(hips=(0.045 * side, 0.01, -0.022 - 0.012 * abs(side)), turn=(0, lean, 0),
                           back=(stoop + back - 1.6 * breath, -1.7 * lean, 2 * side), head=(nod + stoop * 0.2, -0.8 * lean, look),
                           **feet(0.145, 0.045, 0.145), **both("toes", (0, 0, 12), (0, 0, -12))), **more})


def shifting(rest, side, nod=0.0, look=14, **more):
    """Leaning on one leg, then the other for a while, with a look round on the way."""
    def at(where, breath, turn, dip=0.0):
        return easy(side * where, breath, look * turn, nod + dip, **more, **rest)
    return [(0.0, at(1, 0, 0)), (0.9, at(1, 1, 0)), (1.8, at(1, 0, 0.8)), (2.7, at(0.9, 1, 0.8)), (3.6, at(-0.5, 0, -0.4, 2)),
            (4.5, at(-0.6, 1, -1)), (5.4, at(-0.5, 0, -0.8)), (6.3, at(0.8, 1, 0)), (7.2, at(1, 0, 0))]


def behind():
    """Hands clasped behind the back."""
    return dict(**hands(0.055, 0.22, 1.00), **both("elbow", 1, 0.8, 0), left_palm=(0, 1, 0), right_palm=(0, 1, 0), **both("curl", 34, 34))


def belly():
    """Hands resting on a good lunch."""
    return dict(**hands(0.085, -0.265, 1.06), **both("elbow", 1, 0.25, -0.5), **both("palm", 0, 1, 0), **both("curl", 18, 18))


def clasped():
    """Hands together in front, pleased to see you."""
    return dict(**hands(0.055, -0.27, 1.17), **both("elbow", 1, 0.2, -0.8), **both("palm", -1, 0.2, 0), **both("curl", 46, 46))


def folded():
    """Arms crossed."""
    return dict(left_hand=("chest", (-0.115, -0.235, 1.18)), right_hand=("chest", (0.10, -0.285, 1.14)), **both("elbow", 1, 0.2, -0.7),
                left_palm=(0, 1, 0), right_palm=(0, 1, 0), **both("curl", 26, 26))


def chin():
    """A hand to the chin, the other arm holding that elbow."""
    return dict(right_hand=("chest", (-0.035, -0.275, 1.36)), right_elbow=(-0.5, -0.3, -1), right_palm=(0.3, 1, 0), right_curl=58,
                left_hand=("chest", (-0.10, -0.24, 1.07)), left_elbow=(1, 0.3, -0.5), left_palm=(0, 1, 0), left_curl=24)


def swaying():
    """Moving to music only they can hear."""
    def to(side, lift):
        return easy(side * 1.25, 0, 6 * side, 4, **both("elbow", 1, 0.5, -0.4), **both("curl", 30, 30),
                    left_hand=("chest", (0.29, -0.20 - 0.05 * lift, 1.04 + 0.05 * lift)), right_hand=("chest", (-0.29, -0.20 + 0.05 * lift, 1.04 - 0.05 * lift)))
    return [(0.0, to(1, 1)), (0.9, to(-1, -1)), (1.8, to(1, 1))]


def bouncing():
    """Too young to stand still: up on the toes, arms going."""
    def hop(up, side):
        return easy(0.6 * side, 0, 10 * side, -8, hips=(0.03 * side, 0, -0.05 + 0.075 * up), **feet(0.14, 0.045, 0.145 + 0.05 * up),
                    left_toes=(26 * up, 0, 10), right_toes=(26 * up, 0, -10), **hands(0.34, -0.16, 1.00 + 0.10 * up), **both("elbow", 1, 0.6, -0.3), **both("curl", 60, 60))
    return [(0.0, hop(0, 1)), (0.25, hop(1, 1)), (0.5, hop(0, 0.4)), (0.75, hop(1, -0.4)), (1.0, hop(0, -1)), (1.8, hop(0, -1)),
            (2.05, hop(1, -1)), (2.3, hop(0, 0)), (3.2, hop(0, 1))]


def waving():
    """A big hello, from standing easy and back to it."""
    def up(side, lean=1.0):
        return easy(-0.5 * lean, 0, 0, -6, **{**HANGING, "right_hand": ("chest", (-0.33 - 0.07 * side, -0.16, 1.66)), "right_elbow": (-1, 0.1, -0.8),
                                             "right_palm": (0, -1, 0), "right_curl": 4})
    return [(0.0, easy()), (0.35, up(-1)), (0.55, up(1)), (0.75, up(-1)), (0.95, up(1)), (1.15, up(-1)), (1.35, up(1)), (1.75, easy())]


# Seconds for both steps of a stroll, how far a foot goes back while it is down, and how much of the
# time it is. villagers.rs moves them along at STEP / (GROUNDED * STROLL) metres a second.
STROLL, STEP, GROUNDED = 1.2, 0.42, 0.6


def strolling(phase):
    """An easy walk in short, low steps, so that no knee comes through a skirt or a coat."""
    turn = 2 * pi * phase
    pose = easy()
    for side, sign, late in (("left", 1, 0.0), ("right", -1, 0.5)):
        f = (phase + late) % 1.0
        if f < GROUNDED:
            down = f / GROUNDED
            y, z, toes = STEP * (down - 0.5), 0.145 + 0.045 * max(down - 0.75, 0) / 0.25, -8 * max(1 - down / 0.2, 0) + 24 * max(down - 0.75, 0) / 0.25
        else:
            up = (f - GROUNDED) / (1 - GROUNDED)
            y, z = STEP * (0.5 - up * up * (3 - 2 * up)), 0.145 + 0.045 * (1 - up) + 0.050 * sin(pi * up)
            toes = 24 * (1 - up) - 8 * up
        pose[side + "_foot"] = ("world", (sign * 0.105, 0.045 + y, z))
        pose[side + "_toes"] = (toes, 0, sign * 7)
        swing = cos(turn + 2 * pi * late - 0.25)
        # Each arm goes with the other leg.
        pose[side + "_hand"] = ("chest", (sign * 0.285, -0.03 + 0.105 * swing, 0.925 + 0.012 * swing * swing))
        pose[side + "_curl"] = 26
    pose["hips"] = (0.022 * sin(turn), 0.0, -0.040 - 0.012 * cos(2 * turn))
    pose["turn"] = (2, -2 * sin(turn), -5 * cos(turn))
    pose["back"] = (2, 2 * sin(turn), 9 * cos(turn))
    pose["head"] = (0, 0, 0)
    return pose


STANCES = {
    "easy": lambda: shifting(HANGING, 1),
    "hips": lambda: shifting({**LEFT_HIP, **RIGHT_HIP}, 0.7),
    "left_hip": lambda: shifting({**HANGING, **LEFT_HIP}, 1),
    "right_hip": lambda: shifting({**HANGING, **RIGHT_HIP}, -1),
    "behind": lambda: shifting(behind(), 0.6, -4),
    "belly": lambda: shifting(belly(), 0.5, -4, back=-5),
    "clasped": lambda: shifting(clasped(), 0.9, 2),
    "folded": lambda: shifting(folded(), 0.8),
    "chin": lambda: shifting(chin(), -0.7, 6),
    "stoop": lambda: shifting(behind(), 0.4, 2, stoop=20),
    "sway": swaying,
    "bounce": bouncing,
}


def make(rig):
    """Gives `rig` every stance, the wave and the stroll."""
    figure = Figure(rig)
    for clip in ("idle", "walk"):
        forget(rig, clip)
    for name, keys in {**{name: made() for name, made in STANCES.items()}, "wave": waving(),
                       "stroll": [(STROLL * i / 24, strolling(i / 24)) for i in range(25)]}.items():
        bake(figure, name, keys[-1][0], posed(figure, keys, name != "wave"), name != "wave")


def grow(rig, build):
    """Gives a posed rig someone's build, as villagers.rs does in the game."""
    for bone, size in build.get("bones", {}).items():
        rig.pose.bones["mixamorig:" + bone].scale = size
    rig.scale = [side * build.get("size", 1) for side in rig.scale]
