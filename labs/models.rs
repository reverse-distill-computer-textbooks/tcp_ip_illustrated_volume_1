// Pure, offline teaching models. No packet I/O.
use std::net::Ipv4Addr;
fn ip(s: &str) -> u32 {
    u32::from(s.parse::<Ipv4Addr>().expect("valid fixture address"))
}

fn next_hop<'a>(address: u32, routes: &[(u32, u8, &'a str)]) -> Result<Option<&'a str>, &'static str> {
    let mut best = None;
    for &(network, length, label) in routes {
        let shift = 32_u8.checked_sub(length).ok_or("prefix length")?;
        let matches = shift == 32 || (address >> shift) == (network >> shift);
        if matches && best.is_none_or(|(prior, _)| length > prior) {
            best = Some((length, label));
        }
    }
    Ok(best.map(|(_, label)| label))
}

type Span = (usize, usize);
fn receive_spans(spans: &[Span], window: usize) -> Result<Vec<usize>, &'static str> {
    let mut present = vec![false; window];
    let mut frontier = 0;
    let mut output = Vec::new();
    for &(lo, hi) in spans {
        let interval = present.get_mut(lo..hi).ok_or("interval outside model")?;
        interval.fill(true);
        while frontier < window && present[frontier] {
            frontier += 1;
        }
        output.push(frontier);
    }
    Ok(output)
}

fn oracle(spans: &[Span], window: usize) -> Vec<usize> {
    (1..=spans.len())
        .map(|t| (0..window)
             .find(|&i| !spans[..t].iter().any(|&(lo, hi)| lo <= i && i < hi))
             .unwrap_or(window))
        .collect()
}

fn checks() {
    let mut routes = [
        (0, 0, "default"),
        (ip("192.0.2.0"), 24, "campus"),
        (ip("192.0.2.128"), 25, "lab"),
        (ip("192.0.2.200"), 32, "host"),
    ];
    assert_eq!(next_hop(ip("203.0.113.2"), &routes), Ok(Some("default")));
    assert_eq!(next_hop(ip("198.51.100.1"), &[]), Ok(None));
    assert!(next_hop(0, &[(0, 33, "invalid")]).is_err());
    let base = ip("192.0.2.0");
    let mut checks = 0;
    fn visit(routes: &mut [(u32, u8, &str)], pos: usize, base: u32, checks: &mut usize) {
        if pos == routes.len() {
            for i in 0..256 {
                let expected = if i == 200 { "host" } else if i >= 128 { "lab" } else { "campus" };
                assert_eq!(next_hop(base + i, routes), Ok(Some(expected)));
                *checks += 1;
            }
        } else {
            for j in pos..routes.len() {
                routes.swap(pos, j);
                visit(routes, pos + 1, base, checks);
                routes.swap(pos, j);
            }
        }
    }
    visit(&mut routes, 0, base, &mut checks);
    assert_eq!(checks, 6144);
    let options = [(0, 1), (0, 3), (1, 2), (2, 4), (3, 6), (4, 8), (6, 8), (0, 0)];
    let mut count = 0;
    fn traces(trace: &mut Vec<Span>, options: &[Span], count: &mut usize) {
        assert_eq!(receive_spans(trace, 8), Ok(oracle(trace, 8)));
        *count += 1;
        if trace.len() < 4 {
            for &choice in options {
                trace.push(choice);
                traces(trace, options, count);
                trace.pop();
            }
        }
    }
    traces(&mut Vec::new(), &options, &mut count);
    assert_eq!(count, 4681);
    assert!(receive_spans(&[(9, 9)], 8).is_err());
    assert!(receive_spans(&[(3, 2)], 8).is_err());
}

fn main() {
    checks();
    let frontier = receive_spans(&[(0, 3), (4, 8), (0, 3), (3, 4)], 8).unwrap();
    let values: Vec<_> = frontier.into_iter().map(|x| x.to_string()).collect();
    println!("routes checked: 6144");
    println!("traces checked: 4681");
    println!("frontier: {}", values.join(" "));
}
