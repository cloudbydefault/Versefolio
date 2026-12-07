/// Maps Protestant USFM 3-letter book codes (BSB/LSG \\id) to OSIS identifiers used internally.
pub fn osis_from_usfm_id(usfm_id: &str) -> Option<&'static str> {
    match usfm_id.to_uppercase().as_str() {
        "GEN" => Some("Gen"),
        "EXO" => Some("Exod"),
        "LEV" => Some("Lev"),
        "NUM" => Some("Num"),
        "DEU" => Some("Deut"),
        "JOS" => Some("Josh"),
        "JDG" => Some("Judg"),
        "RUT" => Some("Ruth"),
        "1SA" => Some("1Sam"),
        "2SA" => Some("2Sam"),
        "1KI" => Some("1Kgs"),
        "2KI" => Some("2Kgs"),
        "1CH" => Some("1Chr"),
        "2CH" => Some("2Chr"),
        "EZR" => Some("Ezra"),
        "NEH" => Some("Neh"),
        "EST" => Some("Esth"),
        "JOB" => Some("Job"),
        "PSA" => Some("Ps"),
        "PRO" => Some("Prov"),
        "ECC" => Some("Eccl"),
        "SNG" => Some("Song"),
        "ISA" => Some("Isa"),
        "JER" => Some("Jer"),
        "LAM" => Some("Lam"),
        "EZK" => Some("Ezek"),
        "DAN" => Some("Dan"),
        "HOS" => Some("Hos"),
        "JOL" => Some("Joel"),
        "AMO" => Some("Amos"),
        "OBA" => Some("Obad"),
        "JON" => Some("Jonah"),
        "MIC" => Some("Mic"),
        "NAM" => Some("Nah"),
        "HAB" => Some("Hab"),
        "ZEP" => Some("Zeph"),
        "HAG" => Some("Hag"),
        "ZEC" => Some("Zech"),
        "MAL" => Some("Mal"),
        "MAT" => Some("Matt"),
        "MRK" => Some("Mark"),
        "LUK" => Some("Luke"),
        "JHN" => Some("John"),
        "ACT" => Some("Acts"),
        "ROM" => Some("Rom"),
        "1CO" => Some("1Cor"),
        "2CO" => Some("2Cor"),
        "GAL" => Some("Gal"),
        "EPH" => Some("Eph"),
        "PHP" => Some("Phil"),
        "COL" => Some("Col"),
        "1TH" => Some("1Thess"),
        "2TH" => Some("2Thess"),
        "1TI" => Some("1Tim"),
        "2TI" => Some("2Tim"),
        "TIT" => Some("Titus"),
        "PHM" => Some("Phlm"),
        "HEB" => Some("Heb"),
        "JAS" => Some("Jas"),
        "1PE" => Some("1Pet"),
        "2PE" => Some("2Pet"),
        "1JN" => Some("1John"),
        "2JN" => Some("2John"),
        "3JN" => Some("3John"),
        "JUD" => Some("Jude"),
        "REV" => Some("Rev"),
        _ => None,
    }
}

pub fn testament_for_osis(osis: &str) -> &'static str {
    match osis {
        "Matt" | "Mark" | "Luke" | "John" | "Acts" | "Rom" | "1Cor" | "2Cor" | "Gal" | "Eph"
        | "Phil" | "Col" | "1Thess" | "2Thess" | "1Tim" | "2Tim" | "Titus" | "Phlm" | "Heb"
        | "Jas" | "1Pet" | "2Pet" | "1John" | "2John" | "3John" | "Jude" | "Rev" => "NT",
        _ => "OT",
    }
}

pub const CANONICAL_ORDER: &[&str] = &[
    "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1Sam", "2Sam", "1Kgs", "2Kgs",
    "1Chr", "2Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov", "Eccl", "Song", "Isa", "Jer",
    "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab", "Zeph",
    "Hag", "Zech", "Mal", "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor", "2Cor", "Gal",
    "Eph", "Phil", "Col", "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm", "Heb", "Jas",
    "1Pet", "2Pet", "1John", "2John", "3John", "Jude", "Rev",
];

pub fn order_index(osis: &str) -> i32 {
    CANONICAL_ORDER
        .iter()
        .position(|&b| b == osis)
        .map(|i| i as i32 + 1)
        .unwrap_or(999)
}