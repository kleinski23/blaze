"""How the villagers stand about: each has a stance of their own, breathing and shifting their weight.

Posed like the moves in football.py, in the same metres around the same 1.94 m figure facing -y.
Used by model-people.py. A villager's `stance` in cast.json names one; everyone can play the MOVES, and walks as
their build does.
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
            (4.5, at(-0.6, 1, -1)), (5.4, at(-0.5, 0, -0.8)), (6.3, at(0.8, 1, 0)), (7.25, at(1, 0, 0))]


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


def carrying():
    """A forearm out in front, to show what is in that fist; the other hand on the hip."""
    return dict(**RIGHT_HIP, left_hand=("chest", (0.265, -0.255, 1.13)), left_elbow=(0.8, 0.9, -0.6), left_palm=(-1, 0, 0), left_curl=60)


def thumbs():
    """Thumbs behind the straps, well pleased."""
    return dict(**hands(0.135, -0.215, 1.27), **both("elbow", 1, 0.35, -0.5), **both("palm", -0.3, 1, 0), **both("curl", 62, 62))


def swaying():
    """Moving to music only they can hear."""
    def to(side, lift):
        return easy(side * 1.25, 0, 6 * side, 4, **both("elbow", 1, 0.5, -0.4), **both("curl", 30, 30),
                    left_hand=("chest", (0.29, -0.20 - 0.05 * lift, 1.04 + 0.05 * lift)), right_hand=("chest", (-0.29, -0.20 + 0.05 * lift, 1.04 - 0.05 * lift)))
    return [(0.0, to(1, 1)), (1.0, to(-1, -1)), (2.0, to(1, 1))]


def bouncing():
    """Too young to stand still: up on the toes, arms going."""
    def hop(up, side):
        return easy(0.6 * side, 0, 10 * side, -8, hips=(0.03 * side, 0, -0.05 + 0.075 * up), **feet(0.14, 0.045, 0.145 + 0.05 * up),
                    left_toes=(26 * up, 0, 10), right_toes=(26 * up, 0, -10), **hands(0.34, -0.16, 1.00 + 0.10 * up), **both("elbow", 1, 0.6, -0.3), **both("curl", 60, 60))
    return [(0.0, hop(0, 1)), (0.25, hop(1, 1)), (0.5, hop(0, 0.4)), (0.75, hop(1, -0.4)), (1.0, hop(0, -1)), (1.8, hop(0, -1)),
            (2.05, hop(1, -1)), (2.3, hop(0, 0)), (3.25, hop(0, 1))]


def waving():
    """A big hello, from standing easy and back to it."""
    def up(side, lean=1.0):
        return easy(-0.5 * lean, 0, 0, -6, **{**HANGING, "right_hand": ("chest", (-0.33 - 0.07 * side, -0.16, 1.66)), "right_elbow": (-1, 0.1, -0.8),
                                             "right_palm": (0, -1, 0), "right_curl": 4})
    return [(0.0, easy()), (0.35, up(-1)), (0.55, up(1)), (0.75, up(-1)), (0.95, up(1)), (1.15, up(-1)), (1.35, up(1)), (1.75, easy())]


def reach(side, x, y, z, elbow, palm, curl=10):
    """One hand somewhere before the chest or beside the head; +x is out to its own side."""
    sign = 1 if side == "left" else -1
    return {side + "_hand": ("chest", (sign * x, y, z)), side + "_elbow": (sign * elbow[0], *elbow[1:]),
            side + "_palm": (sign * palm[0], *palm[1:]), side + "_curl": curl}


def both_reach(*spot, **more):
    return {**reach("left", *spot, **more), **reach("right", *spot, **more)}


def stretching():
    """Both arms up and the back arched, then all of it let go at once."""
    up = lambda side: easy(0, 1, 0, -10, back=-7, **both_reach(0.27, -0.02, 2.02, (1, 0.3, 0.2), (0, -1, 0), curl=30),
                           hips=(0.02 * side, -0.01, 0.0))
    half = easy(0, 1, 0, 2, back=2, **both_reach(0.36, -0.22, 1.36, (1, 0.4, -0.2), (0, -1, 0), curl=50))
    return [(0.0, easy()), (0.6, half), (1.1, up(0)), (1.7, up(1)), (2.2, up(-1)), (2.7, easy(0.3, -1, 0, 8, back=5)), (3.3, easy())]


def scratching():
    """A scratch at the back of the head, over something that will not come to them."""
    at = lambda dip: easy(-0.8, 0, 12, 8, **{**HANGING, **reach("right", 0.235, 0.05, 1.66 + dip, (1, -0.2, 0.1), (-1, -0.2, 0), curl=36)})
    return [(0.0, easy()), (0.5, at(0)), (0.68, at(0.04)), (0.86, at(0)), (1.04, at(0.04)), (1.22, at(0)), (1.9, at(0.02)), (2.5, easy())]


def shading():
    """A hand over the eyes, to see who is coming."""
    at = lambda look: easy(0.6, 0, look, -3, turn=(0, 2.7, look * 0.25),
                           **{**HANGING, **reach("right", 0.27, -0.13, 1.70, (1, 0.1, -0.4), (0.1, 0.1, -1), curl=6)})
    return [(0.0, easy()), (0.55, at(0)), (1.0, at(24)), (1.8, at(26)), (2.3, at(-26)), (3.0, at(-24)), (3.6, easy())]


def laughing():
    """Hands to the belly and the shoulders going."""
    held = both_reach(0.075, -0.245, 1.07, (1, 0.25, -0.5), (0, 1, 0), curl=20)
    ha = lambda n: easy(0, 0, 0, -14 if n % 2 else -7, back=-6 if n % 2 else 1, hips=(0, 0.01, -0.03 + 0.012 * (n % 2)), **held)
    return [(0.0, easy()), (0.4, ha(0)), *[(0.4 + 0.17 * n, ha(n)) for n in range(1, 8)], (2.3, easy())]


def shrugging():
    """Palms up: who knows?"""
    up = easy(0.5, 0, 0, 2, back=-2, **both_reach(0.36, -0.24, 1.17, (0.7, 0.8, -0.4), (0, -0.2, 1), curl=8))
    return [(0.0, easy()), (0.45, {**up, "head": (3, 9, 6)}), (1.1, {**up, "head": (3, 10, -8)}), (1.7, easy())]


def talking():
    """Telling a story with one hand: the other may be carrying something."""
    def say(x, z, ahead, tilt, look, side):
        return {**easy(side, 0, look, 2, **{**HANGING, **reach("right", x, -ahead, z, (0.8, 0.7, -0.5), (0, -0.3, 1), curl=14)}), "head": (3, tilt, look)}
    return [(0.0, easy()), (0.4, say(0.24, 1.28, 0.30, -5, 3, -0.6)), (0.75, say(0.36, 1.18, 0.26, 4, -3, -0.6)), (1.1, say(0.20, 1.33, 0.30, -4, 4, -0.4)),
            (1.6, say(0.38, 1.22, 0.24, 6, -4, 0.5)), (2.0, say(0.25, 1.30, 0.30, -3, 0, 0.6)), (2.4, say(0.30, 1.16, 0.28, 3, 0, 0.6)), (3.0, easy())]


def hopping():
    """Two jumps for joy."""
    down = easy(hips=(0, 0.02, -0.10), **both_reach(0.33, 0.05, 1.0, (1, 0.8, -0.3), (-1, 0, 0), curl=50))
    up = easy(0, 0, 0, -10, hips=(0, 0, 0.13), **feet(0.13, 0.06, 0.29), left_toes=(34, 0, 8), right_toes=(34, 0, -8),
              **both_reach(0.40, -0.06, 1.86, (1, 0.2, -0.2), (0, -1, 0), curl=6))
    return [(0.0, easy()), (0.2, down), (0.42, up), (0.64, down), (0.86, up), (1.08, down), (1.4, easy())]


# The game reads every third frame of 24 a second: a loop has to end on one, or it hitches as it comes round.
# Quarters of a second always do.
# Seconds for both steps of a stroll, how far a foot goes back while it is down, and how much of the
# time it is. villagers.rs moves them along at STEP / (GROUNDED * the length of the clip) metres a second.
STROLL, STEP, GROUNDED = 1.25, 0.42, 0.6


def strolling(phase, bob=0.012, sink=0.040, lift=0.050, sway=0.022, roll=2, twist=9, swing=0.105, wide=0.285, stoop=2, nod=0, track=0.105, bend=0.0):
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
            y, z = STEP * (0.5 - up * up * (3 - 2 * up)), 0.145 + 0.045 * (1 - up) + lift * sin(pi * up)
            toes = 24 * (1 - up) - 8 * up
        pose[side + "_foot"] = ("world", (sign * track, 0.045 + y, z))
        pose[side + "_toes"] = (toes, 0, sign * 7)
        forth = cos(turn + 2 * pi * late - 0.25)
        # Each arm goes with the other leg.
        pose[side + "_hand"] = ("chest", (sign * wide, -0.03 - bend + swing * forth, 0.925 + bend + 0.012 * forth * forth))
        pose[side + "_curl"] = 26 + 120 * bend
    pose["hips"] = (sway * sin(turn), 0.0, -sink - bob * cos(2 * turn))
    pose["turn"] = (2, -roll * sin(turn), -5 * cos(turn))
    pose["back"] = (stoop, roll * sin(turn), twist * cos(turn))
    pose["head"] = (nod, 0.5 * roll * sin(turn) if roll > 2 else 0, 0)
    return pose


# Everyone's walk, by the `walk` of their build: how long both steps take, and what sets it apart.
WALKS = {
    "stroll": (STROLL, {}),
    # Long legs, dipping at every step with the arms loose.
    "lope": (1.5, dict(bob=0.026, sink=0.052, swing=0.165, twist=12, stoop=5, nod=-3)),
    # Chest out, shoulders rolling.
    "swagger": (1.25, dict(bob=0.016, sway=0.040, roll=4, twist=16, swing=0.12, wide=0.335, stoop=-3, bend=0.04)),
    # Side to side over each foot, arms held off the hips.
    "waddle": (1.125, dict(bob=0.010, sway=0.055, roll=6, twist=6, swing=0.07, wide=0.345, stoop=-2, track=0.12)),
    # Bent over and in no hurry.
    "shuffle": (1.625, dict(bob=0.006, sink=0.050, lift=0.022, sway=0.030, roll=3, twist=4, swing=0.05, stoop=17, nod=-5)),
    # Half a skip.
    "skip": (1.0, dict(bob=0.040, sink=0.030, lift=0.085, sway=0.020, roll=3, twist=14, swing=0.17, stoop=0, nod=-4, bend=0.07)),
}

# Played once and gone back from. villagers.rs picks among them.
MOVES = {"wave": waving, "stretch": stretching, "scratch": scratching, "shade": shading, "laugh": laughing, "shrug": shrugging,
         "talk": talking, "hop": hopping}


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
    "carry": lambda: shifting(carrying(), -0.7),
    "thumbs": lambda: shifting(thumbs(), 0.6, -5, back=-4),
    "stoop": lambda: shifting(behind(), 0.4, 2, stoop=20),
    "sway": swaying,
    "bounce": bouncing,
}


def make(rig):
    """Gives `rig` every stance, move and walk."""
    figure = Figure(rig)
    for clip in ("idle", "walk"):
        forget(rig, clip)
    walks = {name: [(length * i / 24, strolling(i / 24, **how)) for i in range(25)] for name, (length, how) in WALKS.items()}
    for name, keys in {**{name: made() for name, made in STANCES.items()}, **walks}.items():
        bake(figure, name, keys[-1][0], posed(figure, keys, True), True)
    for name, made in MOVES.items():
        keys = made()
        bake(figure, name, keys[-1][0], posed(figure, keys))


def grow(rig, build):
    """Gives a posed rig someone's build, as villagers.rs does in the game."""
    for bone, size in build.get("bones", {}).items():
        rig.pose.bones["mixamorig:" + bone].scale = size
    rig.scale = [side * build.get("size", 1) for side in rig.scale]
