# Appendix B. Computer Clocks

[First-edition contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) · [Reference](https://www.rfc-editor.org/info/rfc5905/)

Clocks provide timestamps, not an automatic global ordering. Distinguish clock offset (constant shift), drift (change in offset), latency variation, and measurement resolution. Use one source's monotonic interval for local duration, and document uncertainty when comparing multiple captures. NTP is a modern reference for synchronization concepts, not evidence that any example clock was configured correctly.

**Worked check.** Host A logs a send at 10.000 and host B logs receipt at 9.980. If synchronization error can exceed 20 ms, the printed order doesn't imply reverse causality. Prefer same-clock round-trip measurements for claims about RTT and state how timestamps were obtained.
