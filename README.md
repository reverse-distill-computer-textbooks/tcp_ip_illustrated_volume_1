# TCP/IP Illustrated, Volume 1: Study guide

Independent companion to W. Richard Stevens, *TCP/IP Illustrated, Volume 1: The Protocols*, first edition, Addison-Wesley Professional, copyright 1994 (ISBN 9780201633467). The [publisher's contents](https://www.informit.com/store/tcp-ip-illustrated-volume-1-the-protocols-9780201633467) and [numbered digital contents](https://www.oreilly.com/library/view/tcp-ip-illustrated/0201633469/) fix the chapter and section order. This is not the second edition coauthored by Kevin Fall.

## Read and run

In the repository root, run `python3 -m http.server 8000`, then open [the searchable reader](http://localhost:8000/). The browser loads pinned Markdown, sanitization, and highlighting libraries from CDNs. Use the direct Markdown links below if you prefer to read without a local server.

Run `sh labs/check.sh` for the paired [Python/Rust labs](labs/README.md). These use documentation addresses and invented observations only. They neither generate packets nor connect to endpoints. Compare what an observation demonstrates with what it merely suggests. A missing reply does not establish the location or cause of loss.

Historical traces are evidence about the systems and standards of their time, not present-day deployment advice. For current TCP terminology see [RFC 9293](https://www.rfc-editor.org/rfc/rfc9293.html). Original notes, diagrams, labs and exercises are covered by this repository's license; no book text, figures, original traces or exercise solutions are redistributed.

## Chapters and appendices

- [1. Introduction](chapters/ch-01.md)
- [2. Link Layer](chapters/ch-02.md)
- [3. IP: Internet Protocol](chapters/ch-03.md)
- [4. ARP: Address Resolution Protocol](chapters/ch-04.md)
- [5. RARP: Reverse Address Resolution Protocol](chapters/ch-05.md)
- [6. ICMP: Internet Control Message Protocol](chapters/ch-06.md)
- [7. Ping Program](chapters/ch-07.md)
- [8. Traceroute Program](chapters/ch-08.md)
- [9. IP Routing](chapters/ch-09.md)
- [10. Dynamic Routing Protocols](chapters/ch-10.md)
- [11. UDP: User Datagram Protocol](chapters/ch-11.md)
- [12. Broadcasting and Multicasting](chapters/ch-12.md)
- [13. IGMP: Internet Group Management Protocol](chapters/ch-13.md)
- [14. DNS: The Domain Name System](chapters/ch-14.md)
- [15. TFTP: Trivial File Transfer Protocol](chapters/ch-15.md)
- [16. BOOTP: Bootstrap Protocol](chapters/ch-16.md)
- [17. TCP: Transmission Control Protocol](chapters/ch-17.md)
- [18. TCP Connection Establishment and Termination](chapters/ch-18.md)
- [19. TCP Interactive Data Flow](chapters/ch-19.md)
- [20. TCP Bulk Data Flow](chapters/ch-20.md)
- [21. TCP Timeout and Retransmission](chapters/ch-21.md)
- [22. TCP Persist Timer](chapters/ch-22.md)
- [23. TCP Keepalive Timer](chapters/ch-23.md)
- [24. TCP Futures and Performance](chapters/ch-24.md)
- [25. SNMP: Simple Network Management Protocol](chapters/ch-25.md)
- [26. Telnet and Rlogin: Remote Login](chapters/ch-26.md)
- [27. FTP: File Transfer Protocol](chapters/ch-27.md)
- [28. SMTP: Simple Mail Transfer Protocol](chapters/ch-28.md)
- [29. NFS: Network File System](chapters/ch-29.md)
- [30. Other TCP/IP Applications](chapters/ch-30.md)
- [Appendix A. The tcpdump Program](chapters/app-a.md)
- [Appendix B. Computer Clocks](chapters/app-b.md)
- [Appendix C. The sock Program](chapters/app-c.md)
- [Appendix D. Solutions to Selected Exercises](chapters/app-d.md)
- [Appendix E. Configurable Options](chapters/app-e.md)
- [Appendix F. Source Code Availability](chapters/app-f.md)
