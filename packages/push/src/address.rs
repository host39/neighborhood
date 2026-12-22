//! Which addresses a message may go to.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddressClass {
    Public,
    /// RFC 1918, loopback, unique local and CGNAT: only for hosts the operator named.
    Private,
    /// Never: link-local and cloud metadata addresses, `0.0.0.0/8`, multicast, broadcast, and the
    /// local-use NAT64 prefix, whose IPv4 address cannot be read.
    Blocked,
}

const ALIBABA_METADATA: Ipv4Addr = Ipv4Addr::new(100, 100, 100, 200);
const AWS_METADATA: Ipv6Addr = Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254);

/// An IPv6 address that carries an IPv4 one (mapped, NAT64, 6to4, compatible) counts as that one.
pub fn classify(ip: IpAddr) -> AddressClass {
    match ip {
        IpAddr::V4(ip) => classify_v4(ip),
        IpAddr::V6(ip) => embedded(ip).map_or_else(|| classify_v6(ip), classify_v4),
    }
}

fn classify_v4(ip: Ipv4Addr) -> AddressClass {
    let [first, second, ..] = ip.octets();
    if first == 0
        || ip.is_link_local()
        || ip == ALIBABA_METADATA
        || ip.is_multicast()
        || ip.is_broadcast()
    {
        return AddressClass::Blocked;
    }
    let cgnat = first == 100 && (64..128).contains(&second);
    if ip.is_private() || ip.is_loopback() || cgnat {
        return AddressClass::Private;
    }
    AddressClass::Public
}

fn classify_v6(ip: Ipv6Addr) -> AddressClass {
    let local_nat64 = ip.segments()[..3] == [0x64, 0xff9b, 1];
    if local_nat64
        || ip.is_unspecified()
        || ip.is_unicast_link_local()
        || ip == AWS_METADATA
        || ip.is_multicast()
    {
        return AddressClass::Blocked;
    }
    if ip.is_loopback() || ip.is_unique_local() {
        return AddressClass::Private;
    }
    AddressClass::Public
}

fn embedded(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let octets = ip.octets();
    let last = Ipv4Addr::new(octets[12], octets[13], octets[14], octets[15]);
    match ip.segments() {
        [0, 0, 0, 0, 0, 0xffff, _, _] | [0x64, 0xff9b, 0, 0, 0, 0, _, _] => Some(last),
        [0x2002, ..] => Some(Ipv4Addr::new(octets[2], octets[3], octets[4], octets[5])),
        [0, 0, 0, 0, 0, 0, _, _] if !ip.is_unspecified() && !ip.is_loopback() => Some(last),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_addresses() {
        let cases = [
            ("8.8.8.8", AddressClass::Public),
            ("172.32.0.1", AddressClass::Public),
            ("100.128.0.1", AddressClass::Public),
            ("2606:4700:4700::1111", AddressClass::Public),
            ("::ffff:8.8.8.8", AddressClass::Public),
            ("64:ff9b::808:808", AddressClass::Public),
            ("10.0.0.1", AddressClass::Private),
            ("172.31.255.255", AddressClass::Private),
            ("192.168.1.10", AddressClass::Private),
            ("127.8.9.10", AddressClass::Private),
            ("100.64.0.1", AddressClass::Private),
            ("::1", AddressClass::Private),
            ("fd12:3456::1", AddressClass::Private),
            ("::ffff:127.0.0.1", AddressClass::Private),
            ("64:ff9b::a00:1", AddressClass::Private),
            ("2002:a00:1::1", AddressClass::Private),
            ("::7f00:1", AddressClass::Private),
            ("0.0.0.0", AddressClass::Blocked),
            ("169.254.169.254", AddressClass::Blocked),
            ("100.100.100.200", AddressClass::Blocked),
            ("224.0.0.1", AddressClass::Blocked),
            ("255.255.255.255", AddressClass::Blocked),
            ("::", AddressClass::Blocked),
            ("fe80::1", AddressClass::Blocked),
            ("ff02::1", AddressClass::Blocked),
            ("fd00:ec2::254", AddressClass::Blocked),
            ("::ffff:169.254.169.254", AddressClass::Blocked),
            ("2002:a9fe:a9fe::1", AddressClass::Blocked),
            ("64:ff9b:1::808:808", AddressClass::Blocked),
        ];
        for (address, expected) in cases {
            let ip = address.parse().expect("an address");
            assert_eq!(classify(ip), expected, "{address}");
        }
    }
}
