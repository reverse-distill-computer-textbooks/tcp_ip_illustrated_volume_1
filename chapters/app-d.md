# Appendix D. Solutions to Selected Exercises

[First-edition contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) · [Reference](https://www.informit.com/store/tcp-ip-illustrated-volume-1-the-protocols-9780201633467)

This guide does not reproduce the book's solutions. Practice from original offline cases and compare your reasoning with the relevant chapter and current standards.

**Try it.** An offline log shows available receiver space of 2 KiB while observed in-flight new data never exceeds 1 KiB. Does flow control prove why the sender did not fill 2 KiB? No: the congestion window, application pacing or a lack of pending data may independently constrain flight. List what additional endpoint observations would distinguish those explanations.
