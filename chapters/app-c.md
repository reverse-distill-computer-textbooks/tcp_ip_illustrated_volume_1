# Appendix C. The sock Program

[First-edition contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) · [Reference](https://www.kohala.com/)

The appendix documents an historical educational utility for exploring socket behavior. Use the book's recorded results to separate stream versus datagram observations, buffer settings versus application record boundaries, and transport close versus application completion. Don't run an old tool on modern infrastructure as part of this guide.

**Worked check.** In a replayed two-column log, the writer emits two records while the receiver logs a single read containing both payloads. This is consistent with a stream. The application needs its own delimiter or length contract; raw read calls do not identify sender write boundaries.
