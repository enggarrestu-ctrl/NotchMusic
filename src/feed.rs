// Jadwal makan sugar glider: sampai 4 jam per hari, diatur langsung di halaman notch.
// Saat jamnya tiba, pengingat tetap tampil di notch sampai "Sudah dikasih makan" ditekan.

pub const MAX: usize = 4;

/// "HH:MM" dari menit sejak tengah malam.
pub fn label(minute: u16) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

/// Geser waktu (menit), berputar dalam 24 jam.
pub fn shift(minute: u16, delta: i32) -> u16 {
    (minute as i32 + delta).rem_euclid(1440) as u16
}

/// Jam baru: 4 jam setelah jadwal terakhir, atau 18:00 bila belum ada.
pub fn next_slot(times: &[u16]) -> u16 {
    times.last().map_or(18 * 60, |&m| shift(m, 240))
}

pub fn message(minute: u16) -> String {
    format!("Waktunya kasih makan sugar glider · {}", label(minute))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_wrap_around_midnight() {
        assert_eq!(label(shift(23 * 60 + 58, 5)), "00:03");
        assert_eq!(label(shift(0, -60)), "23:00");
        assert_eq!(next_slot(&[]), 18 * 60);
        assert_eq!(label(next_slot(&[22 * 60])), "02:00");
    }
}
