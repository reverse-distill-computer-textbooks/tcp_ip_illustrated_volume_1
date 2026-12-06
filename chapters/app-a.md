# Appendix A. The tcpdump Program

[First-edition contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) · [Reference](https://www.tcpdump.org/manpages/tcpdump.1.html)

## A.1 BSD capture architecture

The BSD packet filter is a historical example of separating selection from user-space decoding. In a saved analysis, the available frames reflect whatever capture selection already occurred, not a complete account of all host activity.

## A.2 SunOS interface observation

A network-interface tap reflects a particular interface and observation point. Different hosts or tap positions can report different directions and timing without either record being wrong.

## A.3 SVR4 interface abstraction

The Data Link Provider Interface is an historical OS-specific way to access link-layer observations. Separate link encoding and capture provenance from portable protocol semantics when comparing old tools.

## A.4 Output conventions

Check whether timestamps are absolute or relative, whether byte ranges are printed using relative sequence numbers, and whether lengths refer to payload or captured extent. A clipped header is missing evidence, not evidence of zero length.

## A.5 Study privacy and trust

Use supplied, authorized, redacted captures or synthetic text. Review data for application identifiers and contents before sharing; packet captures are records of other people's activity and may expose credentials or personal information.

## A.6 Endpoint diagnostics

A socket-level trace can reveal local state not observable on the wire. It may also expose sensitive context and does not independently settle what happened on a remote segment. Compare observations by clock and measurement point.
