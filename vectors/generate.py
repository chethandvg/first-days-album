# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama
"""Write the golden vectors for first-days-album from an independent reference.

    python vectors/generate.py           writes the files
    python vectors/generate.py --check   says whether they are up to date

Nothing here runs the package. Where the notes that carry data have to stand is worked out from the measured numbers,
which are typed in here from their sources, and from the mapping as the documentation states it: the two clocks in exact
fractions, the beats of the heart with mpmath at 40 digits.
"""

import json
import sys
from fractions import Fraction as F
from pathlib import Path

from mpmath import mp, mpf

mp.dps = 40
HERE = Path(__file__).resolve().parent
CHECK = "--check" in sys.argv

# Matsuda et al. 2020, Nature 580:124-129: around five hours in human cells.
HUMAN_H = F(5)
# Matsuda et al. 2020, Science 369:1450-1455: 2 to 3 hours in mouse cells.
MOUSE_H = (F(2), F(3))
# O'Rahilly and Mueller 2003, Cells Tissues Organs 173:75-92: at most 38 or 39 somites.
SEGMENTS = 39
# The regions from head to tail; the last one has what is left.
REGIONS = [4, 8, 12, 5, 5]
# Ouyang et al. 2020, BMC Pregnancy and Childbirth 20:533, Table 3: medians at 6 to 10 weeks of gestation.
MEDIANS = [117, 146, 174, 176, 174]


def write(name: str, description: str, cases: list[dict], rel: float = 1e-12, abs_: float = 0.0) -> None:
    doc = {
        "schema": "golden-vectors@1",
        "description": description,
        "tolerance": {"rel": rel, "abs": abs_},
        "cases": cases,
    }
    text = json.dumps(doc, indent=1) + "\n"
    path = HERE / f"{name}.json"
    if CHECK:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            sys.exit(f"{path.name} is not up to date: run python vectors/generate.py")
    else:
        path.write_text(text, encoding="utf-8", newline="\n")


def case(request: dict, layer: str, expected) -> dict:
    return {"fn": "data_notes", "args": [request, layer], "expected": expected}


def error(request: dict, layer: str) -> dict:
    return {"fn": "data_notes", "args": [request, layer], "error": True}


# --- the two clocks ------------------------------------------------------------------------------------


def regions(segments: int) -> list[tuple[int, int]]:
    """The first segment and the number of segments of every region."""
    out, first = [], 0
    for count in [*REGIONS, segments - sum(REGIONS)]:
        out.append((first, count))
        first += count
    return out


# For each version: how much faster than life, the lowest note of the spine in Hz, and its five steps over that note.
# A just D major pentatonic from the D above middle C, an equal one from F, an equal minor one from A.
EQUAL = [mpf(2) ** (mpf(k) / 12) for k in range(12)]
CLOCKS = {
    1: (2700, 440 * mpf(2) ** (mpf(-7) / 12), [mpf(1), mpf(9) / 8, mpf(5) / 4, mpf(3) / 2, mpf(5) / 3]),
    2: (3000, 440 * mpf(2) ** (mpf(-4) / 12), [EQUAL[k] for k in (0, 2, 4, 7, 9)]),
    3: (4000, mpf(440), [EQUAL[k] for k in (0, 3, 5, 7, 10)]),
}


def segments(version: int, human=HUMAN_H, count=SEGMENTS) -> list[dict]:
    factor, home, ladder = CLOCKS[version]
    notes = []
    for first, many in regions(count):
        for i in range(many):
            k = first + i
            hours = k * human
            notes.append(
                {
                    "t": float(hours * 3600 / factor),
                    "at": float(hours),
                    "hz": float(home * ladder[i % 5] * 2 ** (i // 5)),
                    "pan": float(F(6, 10) * (2 * F(k, count - 1) - 1)),
                    "values": {"segment": k + 1, "step": i + 1},
                }
            )
    return notes


def mouse(version: int, human=HUMAN_H, periods=MOUSE_H, count=SEGMENTS) -> list[dict]:
    factor, home, ladder = CLOCKS[version]
    short, long = periods
    where = regions(count)
    # Through the neck, the chest, and the loins with the sacrum.
    stretches = [
        (where[1][0], where[2][0], long),
        (where[2][0], where[3][0], short),
        (where[3][0], where[5][0], (short + long) / 2),
    ]
    notes = []
    for first, until, period in stretches:
        hours = first * human
        while hours < until * human:
            meets = (hours / human).denominator == 1
            notes.append(
                {
                    "t": float(hours * 3600 / factor),
                    "at": float(hours),
                    "hz": float(home * ladder[3] * 2 * (2 if meets else 1)),
                    "pan": 0.45,
                    "values": {"period": float(period), "meets": int(meets)},
                }
            )
            hours += period
    return notes


# --- the heart -----------------------------------------------------------------------------------------


def rate(weeks):
    """The medians stand in the middle of their weeks, with straight lines between them."""
    x = weeks - mpf(13) / 2
    i = min(int(x), 3)
    return MEDIANS[i] + (x - i) * (MEDIANS[i + 1] - MEDIANS[i])


def beats(ages: list, wait_s) -> list[dict]:
    """One beat for each age: each lasts 60 seconds divided by its rate."""
    notes, t = [], mpf(wait_s)
    begin = t
    for age in ages:
        r = rate(age)
        notes.append(
            {"t": float(t), "at": float(t - begin), "pan": 0.0, "values": {"rate": float(r), "weeks": float(age)}}
        )
        t += 60 / r
    return notes


def follows() -> list[dict]:
    # 80 bars, the heart from beat 16 on with two beats to a beat of the music, and 20 beats more after the last bar.
    # The age runs evenly from beat to beat of the heart, from 6.5 to 10.5 weeks.
    many = 2 * (320 - 16)
    ages = [mpf(13) / 2 + 4 * mpf(min(i, many)) / many for i in range(many + 40)]
    return beats(ages, 16 * mpf(60) / (mpf(117) / 2))


def steps() -> list[dict]:
    # Sections of 12, 16, 16, 16 and 12 bars, one for each week; in the last two bars of a week the age moves on evenly.
    ends = [48, 112, 176, 240, 288 + 20]
    ages = []
    for i in range(2 * (308 - 8)):
        beat = 8 + mpf(i) / 2
        week = next(k for k, end in enumerate(ends) if beat < end)
        on = max(mpf(0), (beat - (ends[week] - 8)) / 8) if week < 4 else mpf(0)
        ages.append(mpf(13) / 2 + week + on)
    return beats(ages, 8 * mpf(60) / (mpf(117) / 2))


def stands() -> list[dict]:
    # 12, 12, 12, 12 and 8 bars, with 2, 2.5, 3, 3 and 3 beats of the heart to a beat of the music, and 16 beats at
    # the end.
    lengths = [48 - 16, 48, 48, 48, 32 + 16]
    ages = []
    for week, (long, per_beat) in enumerate(zip(lengths, (2, F(5, 2), 3, 3, 3), strict=True)):
        ages += [mpf(13) / 2 + week] * int(long * per_beat)
    return beats(ages, 16 * mpf(60) / (mpf(117) / 2))


def main() -> None:
    clock = {"track": "clock"}
    write(
        "clocks",
        "Where every segment and every tick of the mouse's clock stands, and how high it sounds, from the periods, "
        "the count and the stated factor.",
        [
            *(case({**clock, "version": v}, "segments", segments(v)) for v in (1, 2, 3)),
            *(case({**clock, "version": v}, "mouse", mouse(v)) for v in (1, 2, 3)),
            # Other data: a slower human clock, a wider range for the mouse, one segment less.
            *(
                case({**clock, "data": {"human_period_h": 6, "mouse_period_h": [1.5, 4], "segments": 38}}, layer, notes)
                for layer, notes in (
                    ("segments", segments(1, F(6), 38)),
                    ("mouse", mouse(1, F(6), (F(3, 2), F(4)), 38)),
                )
            ),
            error(clock, "heart"),
            error(clock, "drums"),
            error({"track": "genesis"}, "segments"),
            error({"track": "clock", "version": 4}, "segments"),
            error(
                {"track": "clock", "data": {"human_period_h": 2, "mouse_period_h": [2, 3], "segments": 39}}, "segments"
            ),
        ],
        rel=1e-9,
        # The score has its beats, its pitches and its home note to a millionth, and the highest note is twelve times
        # the home note.
        abs_=5e-6,
    )
    write(
        "heart",
        "Where every beat of the heart stands: 60 seconds divided by its rate after the one before, at the age that "
        "the version gives it.",
        [
            case({"track": "heartbeat", "version": 1}, "heart", follows()),
            case({"track": "heartbeat", "version": 2}, "heart", steps()),
            case({"track": "heartbeat", "version": 3}, "heart", stands()),
            error({"track": "heartbeat"}, "segments"),
        ],
        rel=1e-9,
        abs_=5e-6,
    )


if __name__ == "__main__":
    main()
