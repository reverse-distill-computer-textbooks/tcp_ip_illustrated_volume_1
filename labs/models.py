"""Offline models. Inputs are invented labels, addresses, and byte intervals."""
from itertools import permutations
from ipaddress import IPv4Address

ROUTES = [
    ("0.0.0.0", 0, "default"),
    ("192.0.2.0", 24, "campus"),
    ("192.0.2.128", 25, "lab"),
    ("192.0.2.200", 32, "host"),
]

def next_hop(address, routes):
    """Longest matching prefix; a tie goes to the first entry in this model."""
    ip = int(IPv4Address(address))
    best, hop = -1, None
    for network, length, label in routes:
        if not 0 <= length <= 32:
            raise ValueError("prefix length")
        if length > best and ip >> (32 - length) == int(IPv4Address(network)) >> (32 - length):
            best, hop = length, label
    return hop

def receive_spans(spans, window=8):
    """Return the first missing offset after each observed interval."""
    if window < 0:
        raise ValueError("negative window")
    present = [False] * window
    frontier = 0
    answer = []
    for lo, hi in spans:
        if not 0 <= lo <= hi <= window:
            raise ValueError("interval outside model")
        for i in range(lo, hi):
            present[i] = True
        while frontier < window and present[frontier]:
            frontier += 1
        answer.append(frontier)
    return answer

def oracle(spans, window=8):
    """Recompute each frontier from scratch against the observation history."""
    return [next((i for i in range(window)
                  if not any(lo <= i < hi for lo, hi in spans[:t])), window)
            for t in range(1, len(spans) + 1)]

def checks():
    assert next_hop("203.0.113.2", ROUTES) == "default"
    assert next_hop("198.51.100.1", []) is None
    for i in range(256):
        answer = "host" if i == 200 else "lab" if i >= 128 else "campus"
        for order in permutations(ROUTES):
            assert next_hop(f"192.0.2.{i}", order) == answer
    options = [(0, 1), (0, 3), (1, 2), (2, 4), (3, 6), (4, 8), (6, 8), (0, 0)]
    import itertools
    for n in range(5):
        for trace in itertools.product(options, repeat=n):
            assert receive_spans(trace) == oracle(trace)
    for invalid in [(-1, 2), (9, 9), (3, 2)]:
        try:
            receive_spans([invalid])
        except ValueError:
            continue
        raise AssertionError("invalid interval accepted")

if __name__ == "__main__":
    checks()
    print("routes checked: 6144")
    print("traces checked: 4681")
    print("frontier:", *receive_spans([(0, 3), (4, 8), (0, 3), (3, 4)]))
