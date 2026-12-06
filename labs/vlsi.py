#!/usr/bin/env python3
"""Original educational checkpoints. No transistor-level claims."""
import math
import sys

K = 1.380649e-23


def midpoint_ps(kohm, ff):
    return math.log(2) * kohm * ff


def zero_defect_probability(density, area):
    return math.exp(-density * area)


def shifts(bits):
    reg = 0
    for bit in bits:
        reg = ((reg << 1) | bit) & 15
        yield reg


def translate(rect, dx, dy):
    x0, y0, x1, y1 = rect
    return (x0 + dx, y0 + dy, x1 + dx, y1 + dy)


def intersects(a, b):
    return max(a[0], b[0]) < min(a[2], b[2]) and max(a[1], b[1]) < min(a[3], b[3])


def add4(a, b):
    total = a + b
    result = total & 15
    return result, int(total > 15), int((~(a ^ b) & (a ^ result) & 8) != 0)


def controller(events):
    """Simplified fetch, read, compute, write; fetch waits for acceptance."""
    names = ("fetch", "read", "compute", "write")
    state = 0
    for ready in events:
        yield names[state]
        if state != 0 or ready:
            state = (state + 1) % 4


def c_element(a, b, q):
    return a if a == b else q


def tests():
    assert math.isclose(midpoint_ps(2, 50), 69.31471805599453)
    assert zero_defect_probability(0, 1) == 1
    assert zero_defect_probability(0.2, 1) < zero_defect_probability(0.2, 0.5)
    assert list(shifts([1, 0, 1, 1, 0])) == [1, 2, 5, 11, 6]
    assert intersects((0, 0, 4, 2), (3, 0, 7, 2))
    assert not intersects((0, 0, 4, 2), (4, 0, 8, 2))
    for a in range(16):
        for b in range(16):
            y, carry, ov = add4(a, b)
            signed = (a if a < 8 else a - 16) + (b if b < 8 else b - 16)
            assert (y, carry, ov) == ((a + b) % 16, (a + b) // 16, int(not -8 <= signed <= 7))
    assert list(controller([False, True, False, False, False])) == ["fetch", "fetch", "read", "compute", "write"]
    for a in range(2):
        for b in range(2):
            for q in range(2):
                assert c_element(a, b, q) == ((a & b) | ((a | b) & q))
    assert sum(a*b for a,b in zip([1,2,3], [4,5,6], strict=True)) == 32
    assert K * 600 * math.log(2) == 2 * (K * 300 * math.log(2))


def rows():
    rect = (0, 0, 4, 2)
    y, carry, ov = add4(7, 1)
    return [
        f"1 midpoint_ps={midpoint_ps(2, 50):.2f}",
        f"2 yield={zero_defect_probability(0.2, 1):.4f}",
        "3 shifted=" + ",".join(f"{x:04b}" for x in shifts([1,0,1,1])),
        f"4 overlap={int(intersects(rect, translate(rect, 3, 0)))} touch={int(intersects(rect, translate(rect, 4, 0)))}",
        f"5 result={y} carry={carry} overflow={ov}",
        "6 trace=" + ",".join(controller([False, True, False, False, False])),
        f"7 setup_slack_ps={1000-70-700-80} hold_state={c_element(0,1,1)}",
        f"8 dot={sum(a*b for a,b in zip([1,2,3], [4,5,6], strict=True))}",
        f"9 erasure_j_per_bit={K*300*math.log(2):.6e}",
    ]


if __name__ == "__main__":
    tests()
    data = rows()
    args = sys.argv[1:]
    if not args:
        print(*data, sep="\n")
    elif len(args) == 1 and args[0] in "1 2 3 4 5 6 7 8 9".split():
        print(data[int(args[0])-1])
    else:
        sys.exit("usage: vlsi.py [chapter 1–9]")
