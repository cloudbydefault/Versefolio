//! Label priority for biblical atlas (display only; coordinates remain authoritative).

const MAJOR: &[(&str, u32)] = &[
    ("jerusalem", 100),
    ("bethlehem", 95),
    ("nazareth", 95),
    ("jericho", 90),
    ("hebron", 88),
    ("samaria", 85),
    ("dothan", 82),
    ("damascus", 90),
    ("babylon", 92),
    ("nineveh", 88),
    ("alexandria", 90),
    ("antioch", 88),
    ("ephesus", 88),
    ("athens", 90),
    ("corinth", 85),
    ("rome", 95),
    ("capernaum", 86),
    ("sea of galilee", 84),
    ("mount sinai", 80),
    ("caesarea", 78),
];

pub fn label_priority(display_name: &str, scripture_ref_count: u32) -> u32 {
    let norm = display_name.to_ascii_lowercase();
    let mut base = 20u32;
    for (needle, score) in MAJOR {
        if norm.contains(needle) {
            base = base.max(*score);
        }
    }
    base.saturating_add((scripture_ref_count.min(50)) as u32)
}

pub fn location_group_key(latitude: f64, longitude: f64) -> String {
    format!("{:.3},{:.3}", latitude, longitude)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_place_gets_high_priority() {
        assert!(label_priority("Jerusalem", 5) >= 100);
        assert!(label_priority("Dothan", 2) >= 82);
    }
}