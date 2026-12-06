# Offline labs: longest prefix and cumulative progress

Run `sh labs/check.sh` from the repository root using Python 3 and Rust 1.82
or newer. No network operation or external data is involved.

- **Route selection (chapters 3 and 10):** At address 192.0.2.200 the /24,
  /25, and /32 entries all match, but the host entry wins. The fixed oracle
  partitions all 256 documentation addresses into labels. Both implementations
  test that partition against all 24 table permutations. Equal-length
  ambiguity is deliberately a first-entry tie, not a production routing policy.
- **Cumulative progress (chapters 17 and 20):** Feed four observations to a
  toy receiver: bytes [0,3), then [4,8), then a repeat of [0,3), then [3,4).
  The next missing byte is first 3, then still 3, then 3, and finally 8.
  Each implementation independently recomputes the first missing byte from
  scratch to check all 4,681 traces of lengths zero to four over eight
  possible observations. This is a bounded byte-offset model, not a TCP stack:
  there is no sequence wrap, timing, actual ACK generation, or packet parser.
