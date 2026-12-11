//! The Network tab's readings: what the network cards have moved so far,
//! from one cheap Windows call (GetIfTable2). Nothing runs while the tab is
//! closed; the tab reads once a second while it is open.

pub mod panel;

use std::ffi::c_void;

use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;

/// Bytes moved so far on the cards that are up, and the card in use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Counters {
    pub down: u64,
    pub up: u64,
    pub link: Option<Link>,
}

/// The card that has moved the most: the one the internet goes through.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    pub wifi: bool,
    /// Bits per second the card is connected at; 0 when Windows doesn't say.
    pub speed: u64,
}

/// Reads the counters. Filter-layer duplicates (QoS, WFP) and loopback are
/// skipped so nothing counts twice. Fails soft: zeros and no card.
pub fn read() -> Counters {
    const HARDWARE: u8 = 1;
    const FILTER: u8 = 2;
    const LOOPBACK: u32 = 24;
    const WIFI: u32 = 71;
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) }.is_err() || table.is_null() {
        return Counters::default();
    }
    let mut out = Counters::default();
    let mut busiest = 0u64;
    unsafe {
        let t = &*table;
        for r in std::slice::from_raw_parts(t.Table.as_ptr(), t.NumEntries as usize) {
            let f = r.InterfaceAndOperStatusFlags._bitfield;
            if r.Type == LOOPBACK || r.OperStatus != IfOperStatusUp || f & HARDWARE == 0 || f & FILTER != 0 {
                continue;
            }
            out.down += r.InOctets;
            out.up += r.OutOctets;
            let moved = r.InOctets + r.OutOctets;
            if out.link.is_none() || moved > busiest {
                busiest = moved;
                let n = r.Alias.iter().position(|&c| c == 0).unwrap_or(r.Alias.len());
                let speed = r.ReceiveLinkSpeed.max(r.TransmitLinkSpeed);
                out.link = Some(Link {
                    name: String::from_utf16_lossy(&r.Alias[..n]),
                    wifi: r.Type == WIFI,
                    speed: if speed == u64::MAX { 0 } else { speed },
                });
            }
        }
        FreeMibTable(table as *const c_void);
    }
    out
}

/// Bytes moved between two readings. A card that reconnected starts again
/// from zero, so a smaller reading means everything in it is new.
pub fn moved(before: u64, now: u64) -> u64 {
    if now >= before { now - before } else { now }
}

/// A speed in bits per second, as internet speeds are usually given.
pub fn fmt_speed(bits: u64) -> String {
    const K: f64 = 1000.0;
    let b = bits as f64;
    if b < K * K {
        format!("{:.0} Kbps", b / K)
    } else if b < K * K * K {
        let m = b / (K * K);
        if m < 100.0 { format!("{m:.1} Mbps") } else { format!("{m:.0} Mbps") }
    } else {
        format!("{:.1} Gbps", b / (K * K * K))
    }
}

/// An amount of data.
pub fn fmt_bytes(bytes: u64) -> String {
    const K: f64 = 1024.0;
    let b = bytes as f64;
    if b < K * K {
        format!("{:.0} KB", b / K)
    } else if b < K * K * K {
        format!("{:.1} MB", b / (K * K))
    } else {
        format!("{:.2} GB", b / (K * K * K))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reconnected_card_counts_from_zero() {
        assert_eq!(moved(100, 250), 150);
        assert_eq!(moved(5_000, 300), 300);
        assert_eq!(moved(7, 7), 0);
    }

    #[test]
    fn speeds_pick_a_unit() {
        assert_eq!(fmt_speed(0), "0 Kbps");
        assert_eq!(fmt_speed(850_000), "850 Kbps");
        assert_eq!(fmt_speed(12_400_000), "12.4 Mbps");
        assert_eq!(fmt_speed(433_000_000), "433 Mbps");
        assert_eq!(fmt_speed(1_200_000_000), "1.2 Gbps");
    }

    #[test]
    fn amounts_pick_a_unit() {
        assert_eq!(fmt_bytes(512 * 1024), "512 KB");
        assert_eq!(fmt_bytes(12 * 1024 * 1024 + 300 * 1024), "12.3 MB");
        assert_eq!(fmt_bytes(3 * 1024 * 1024 * 1024 / 2), "1.50 GB");
    }

    #[test]
    fn reading_the_cards_does_not_fail() {
        // Whatever the machine has: the call works and nothing is negative.
        let c = read();
        if let Some(l) = c.link {
            assert!(!l.name.is_empty());
        }
    }
}
