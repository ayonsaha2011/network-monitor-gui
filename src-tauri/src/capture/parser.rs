use crate::core::packet::{Header, NetworkPacket, PacketDirection, Protocol};
use pnet::datalink::{self, NetworkInterface};
use pnet::packet::ethernet::{EtherTypes, EthernetPacket};
use pnet::packet::icmp::IcmpPacket;
use pnet::packet::ipv4::Ipv4Packet;
use pnet::packet::ipv6::Ipv6Packet;
use pnet::packet::tcp::TcpPacket;
use pnet::packet::udp::UdpPacket;
use pnet::packet::Packet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Parse a raw packet into a NetworkPacket
pub fn parse_packet(
    packet_data: &[u8],
    _interface: &NetworkInterface,
    local_ips: &[IpAddr],
) -> Option<NetworkPacket> {
    let ethernet_packet = EthernetPacket::new(packet_data)?;

    let (source_ip, dest_ip, protocol, payload, mut ip_headers) = match ethernet_packet.get_ethertype() {
        EtherTypes::Ipv4 => {
            let ip_payload = ethernet_packet.payload();
            let ipv4_packet = Ipv4Packet::new(ip_payload)?;
            let source_ip = IpAddr::V4(ipv4_packet.get_source());
            let dest_ip = IpAddr::V4(ipv4_packet.get_destination());
            let protocol = Protocol::from(ipv4_packet.get_next_level_protocol());
            let payload = ipv4_packet.payload().to_vec();

            // IPv4 headers
            let ip_headers = vec![
                Header::new("IP Version".to_string(), "IPv4".to_string()),
                Header::new("TTL".to_string(), ipv4_packet.get_ttl().to_string()),
                Header::new("Total Length".to_string(), ipv4_packet.get_total_length().to_string()),
                Header::new("Identification".to_string(), ipv4_packet.get_identification().to_string()),
            ];

            (source_ip, dest_ip, protocol, payload, ip_headers)
        }
        EtherTypes::Ipv6 => {
            let ip_payload = ethernet_packet.payload();
            let ipv6_packet = Ipv6Packet::new(ip_payload)?;
            let source_ip = IpAddr::V6(ipv6_packet.get_source());
            let dest_ip = IpAddr::V6(ipv6_packet.get_destination());
            let protocol = Protocol::from(ipv6_packet.get_next_header());
            let payload = ipv6_packet.payload().to_vec();

            // IPv6 headers
            let ip_headers = vec![
                Header::new("IP Version".to_string(), "IPv6".to_string()),
                Header::new("Hop Limit".to_string(), ipv6_packet.get_hop_limit().to_string()),
                Header::new("Payload Length".to_string(), ipv6_packet.get_payload_length().to_string()),
            ];

            (source_ip, dest_ip, protocol, payload, ip_headers)
        }
        _ => return None,
    };

    let (source_port, dest_port, mut protocol_headers, payload_data) = match protocol {
        Protocol::Tcp => {
            let tcp_packet = TcpPacket::new(&payload)?;
            let source_port = tcp_packet.get_source();
            let dest_port = tcp_packet.get_destination();
            let headers = vec![
                Header::new("Protocol".to_string(), "TCP".to_string()),
                Header::new("Source Port".to_string(), source_port.to_string()),
                Header::new("Destination Port".to_string(), dest_port.to_string()),
                Header::new("Sequence Number".to_string(), tcp_packet.get_sequence().to_string()),
                Header::new("Acknowledgement".to_string(), tcp_packet.get_acknowledgement().to_string()),
                Header::new("Flags".to_string(), format_tcp_flags(tcp_packet.get_flags())),
                Header::new("Window Size".to_string(), tcp_packet.get_window().to_string()),
                Header::new("Checksum".to_string(), format!("0x{:04x}", tcp_packet.get_checksum())),
                Header::new("Data Offset".to_string(), tcp_packet.get_data_offset().to_string()),
            ];
            let payload_data = tcp_packet.payload().to_vec();
            (source_port, dest_port, headers, payload_data)
        }
        Protocol::Udp => {
            let udp_packet = UdpPacket::new(&payload)?;
            let source_port = udp_packet.get_source();
            let dest_port = udp_packet.get_destination();
            let headers = vec![
                Header::new("Protocol".to_string(), "UDP".to_string()),
                Header::new("Source Port".to_string(), source_port.to_string()),
                Header::new("Destination Port".to_string(), dest_port.to_string()),
                Header::new("Length".to_string(), udp_packet.get_length().to_string()),
                Header::new("Checksum".to_string(), format!("0x{:04x}", udp_packet.get_checksum())),
            ];
            let payload_data = udp_packet.payload().to_vec();
            (source_port, dest_port, headers, payload_data)
        }
        Protocol::Icmp => {
            let icmp_packet = IcmpPacket::new(&payload)?;
            let type_val = icmp_packet.get_icmp_type().0;
            let code_val = icmp_packet.get_icmp_code().0;
            let headers = vec![
                Header::new("Protocol".to_string(), "ICMP".to_string()),
                Header::new("Type".to_string(), format_icmp_type(type_val)),
                Header::new("Type Code".to_string(), type_val.to_string()),
                Header::new("Code".to_string(), code_val.to_string()),
                Header::new("Checksum".to_string(), format!("0x{:04x}", icmp_packet.get_checksum())),
            ];
            let payload_data = icmp_packet.payload().to_vec();
            (0, 0, headers, payload_data)
        }
        Protocol::Unknown => {
            let headers = vec![
                Header::new("Protocol".to_string(), "Unknown".to_string()),
            ];
            let payload_data = payload;
            (0, 0, headers, payload_data)
        }
    };

    // Combine IP headers with protocol headers
    ip_headers.append(&mut protocol_headers);
    let headers = ip_headers;

    // Determine direction
    let direction = if local_ips.contains(&source_ip) {
        PacketDirection::Outgoing
    } else if local_ips.contains(&dest_ip) {
        PacketDirection::Incoming
    } else {
        PacketDirection::Unknown
    };

    let mut packet = NetworkPacket::new(source_ip, source_port, dest_ip, dest_port, protocol, packet_data.len())
        .with_direction(direction)
        .with_headers(headers);

    // Only include payload if it's not empty and not too large
    if !payload_data.is_empty() && payload_data.len() <= 4096 {
        packet = packet.with_payload(payload_data);
    }

    Some(packet)
}

/// Format TCP flags
fn format_tcp_flags(flags: u8) -> String {
    let mut flags_str = String::new();
    if flags & 0x01 != 0 {
        flags_str.push_str("FIN ");
    }
    if flags & 0x02 != 0 {
        flags_str.push_str("SYN ");
    }
    if flags & 0x04 != 0 {
        flags_str.push_str("RST ");
    }
    if flags & 0x08 != 0 {
        flags_str.push_str("PSH ");
    }
    if flags & 0x10 != 0 {
        flags_str.push_str("ACK ");
    }
    if flags & 0x20 != 0 {
        flags_str.push_str("URG ");
    }
    if flags & 0x40 != 0 {
        flags_str.push_str("ECE ");
    }
    if flags & 0x80 != 0 {
        flags_str.push_str("CWR ");
    }
    flags_str.trim().to_string()
}

/// Format ICMP type
fn format_icmp_type(type_val: u8) -> String {
    match type_val {
        0 => "Echo Reply".to_string(),
        3 => "Destination Unreachable".to_string(),
        4 => "Source Quench".to_string(),
        5 => "Redirect".to_string(),
        8 => "Echo Request".to_string(),
        11 => "Time Exceeded".to_string(),
        12 => "Parameter Problem".to_string(),
        13 => "Timestamp".to_string(),
        14 => "Timestamp Reply".to_string(),
        15 => "Information Request".to_string(),
        16 => "Information Reply".to_string(),
        _ => format!("Type({})", type_val),
    }
}

/// Get all local IP addresses
pub fn get_local_ips() -> Vec<IpAddr> {
    let mut ips = Vec::new();

    for iface in datalink::interfaces() {
        for ipnet in iface.ips {
            ips.push(ipnet.ip());
        }
    }

    // Add loopback addresses
    ips.push(IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
    ips.push(IpAddr::V6(Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 1)));

    ips
}

/// Get the default network interface for packet capture
pub fn get_default_interface() -> Option<NetworkInterface> {
    let interfaces = datalink::interfaces();

    // Try to find a non-loopback interface with an IP address
    for iface in &interfaces {
        if !iface.is_loopback() && !iface.ips.is_empty() {
            return Some(iface.clone());
        }
    }

    // Fallback to loopback
    interfaces.iter().find(|iface| iface.is_loopback()).cloned()
}
