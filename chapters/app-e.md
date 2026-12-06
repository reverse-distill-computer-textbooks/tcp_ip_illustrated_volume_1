# Appendix E. Configurable Options

[First-edition contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) · [Reference](https://www.informit.com/store/tcp-ip-illustrated-volume-1-the-protocols-9780201633467)

## E.1 BSD/386 configuration as evidence

A legacy forwarding default represents a selected role for the host, not a property guaranteed by the IP protocol. Compare the documented host/router distinction before interpreting the historical example.

## E.2 SunOS defaults and variants

The existence of similar option names doesn't imply matching defaults, scope, or persistence. Keep vintage and platform attached to every quoted configuration observation.

## E.3 System V Release 4 comparison

Separate policy-level possibilities such as forwarding from details of a management interface. Avoid projecting the book's System V implementation details onto another release.

## E.4 Solaris scope and categories

The appendix groups options by subsystem. For diagnosis, distinguish per-connection behaviors, protocol defaults, and machine-wide policy. This guide supplies neither configuration commands nor recommendations for legacy systems.

## E.5 AIX terminology

Match the effect of an option rather than string similarity. A documented choice may be scoped differently and produce a misleading comparison if read without units or platform context.

## E.6 4.4BSD and portability

Historical sources help explain an observed trace; present defaults must be verified independently. A reproducible annotation includes platform, release, policy source and observation method rather than copying one old tuning table.
