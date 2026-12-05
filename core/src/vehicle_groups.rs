// 载具按用途分组：查表（游戏里的模型名）优先，新车型靠关键词和尺寸兜底。
// 数据文件里写成 "分类|名字" 时以数据为准，见 menu::load。

pub(crate) const GROUPS: [&str; 21] = ["Boats", "Aircraft", "Mid-size", "Trailers", "Sports", "Vans & Trucks", "Motorcycles", "Full-size", "SUVs & Off-road", "Compacts", "Pickups", "Muscle", "Sedans", "Classics", "Utility & Farm", "Buses", "Armoured", "Trains", "Emergency", "Golf carts", "Luxury"];

const KNOWN: [(&str, &str); 327] = [
        ("216cstreamer", "Full-size"),
        ("airbus", "Buses"),
        ("airgator", "Full-size"),
        ("airmule", "Vans & Trucks"),
        ("airtug", "Compacts"),
        ("akane", "Motorcycles"),
        ("aleutian", "SUVs & Off-road"),
        ("allander", "SUVs & Off-road"),
        ("alvinov1", "Compacts"),
        ("ambulance", "Emergency"),
        ("ambulance2", "Emergency"),
        ("animus", "Sports"),
        ("apc", "Armoured"),
        ("aphid", "Compacts"),
        ("arcturus", "Mid-size"),
        ("asterope2", "Sedans"),
        ("astron", "Sports"),
        ("avarus", "Motorcycles"),
        ("azure", "Compacts"),
        ("baletrailer", "Trailers"),
        ("baller2", "SUVs & Off-road"),
        ("baller8", "SUVs & Off-road"),
        ("bandito", "Mid-size"),
        ("banshee", "Sports"),
        ("benson", "Vans & Trucks"),
        ("bfinjection4", "Motorcycles"),
        ("biff", "Vans & Trucks"),
        ("bison", "Pickups"),
        ("bison1800", "Pickups"),
        ("bison3800", "Pickups"),
        ("bison4", "Pickups"),
        ("bison900", "Pickups"),
        ("blade500", "Classics"),
        ("blast", "Mid-size"),
        ("blazer4", "Motorcycles"),
        ("blista2", "Mid-size"),
        ("bmx", "Motorcycles"),
        ("bobcatxl", "Pickups"),
        ("bogan", "Mid-size"),
        ("bombora", "Boats"),
        ("boxville", "Vans & Trucks"),
        ("brigade", "Armoured"),
        ("buccaneer", "Classics"),
        ("buffalo", "Muscle"),
        ("buffalo6", "Muscle"),
        ("bulldozer", "Utility & Farm"),
        ("burrito", "Vans & Trucks"),
        ("bus2", "Buses"),
        ("bus2_dmg", "Buses"),
        ("bus2_frag", "Buses"),
        ("buzzard", "Aircraft"),
        ("caddy", "Golf carts"),
        ("caddy2", "Golf carts"),
        ("calder", "Boats"),
        ("caracara4x4", "Pickups"),
        ("carbonizzare", "Sports"),
        ("carbonrs", "Motorcycles"),
        ("cargobob", "Aircraft"),
        ("cavalcade3", "SUVs & Off-road"),
        ("chavosxs", "Sports"),
        ("cheetah2", "Sports"),
        ("chino", "Mid-size"),
        ("clarion", "Full-size"),
        ("cliffhanger", "Motorcycles"),
        ("coach", "Buses"),
        ("coastguard", "Boats"),
        ("comet7", "Sports"),
        ("cometretro", "Sports"),
        ("contender", "Pickups"),
        ("coquette", "Sports"),
        ("coquette2", "Sports"),
        ("coquette4", "Sports"),
        ("crake", "Aircraft"),
        ("crane", "Utility & Farm"),
        ("crawler", "Mid-size"),
        ("cretacean", "Aircraft"),
        ("cruiser", "Compacts"),
        ("crusher", "Utility & Farm"),
        ("cypher", "Sports"),
        ("declasse500", "Mid-size"),
        ("devanity", "Vans & Trucks"),
        ("deviant", "Sports"),
        ("dibnah", "Aircraft"),
        ("digger", "Utility & Farm"),
        ("dinghy", "Boats"),
        ("dodo", "Aircraft"),
        ("dominator", "Muscle"),
        ("dominator7", "Muscle"),
        ("dominator9", "Muscle"),
        ("dominatorbuggy", "Muscle"),
        ("dominatorclassic", "Classics"),
        ("dorado", "SUVs & Off-road"),
        ("double", "Motorcycles"),
        ("drafter", "Mid-size"),
        ("dubsta", "SUVs & Off-road"),
        ("dump", "Utility & Farm"),
        ("duster", "Aircraft"),
        ("duster2", "Aircraft"),
        ("dzy200", "Compacts"),
        ("dzy80", "Compacts"),
        ("eboost", "Compacts"),
        ("elegy", "Sports"),
        ("emerus", "Sports"),
        ("emperor", "Classics"),
        ("enduro", "Motorcycles"),
        ("erode", "Compacts"),
        ("esskey", "Motorcycles"),
        ("fcr", "Motorcycles"),
        ("feroci", "Mid-size"),
        ("firetruk2", "Emergency"),
        ("flatdeck", "Utility & Farm"),
        ("forklift", "Utility & Farm"),
        ("fortune", "Aircraft"),
        ("fr36", "Mid-size"),
        ("freight", "Trains"),
        ("freightcar", "Trains"),
        ("freightgrain", "Trains"),
        ("freighttrailer", "Trailers"),
        ("furia", "Sports"),
        ("furrowtc2350", "Full-size"),
        ("futo", "Mid-size"),
        ("ganado", "SUVs & Off-road"),
        ("gauntlet4", "Muscle"),
        ("gauntlet5", "Muscle"),
        ("golfcarthotrod", "Golf carts"),
        ("graintrailer", "Trailers"),
        ("granger", "SUVs & Off-road"),
        ("granger3600lx", "SUVs & Off-road"),
        ("gresleyxt", "SUVs & Off-road"),
        ("greta", "Mid-size"),
        ("grouse", "Mid-size"),
        ("growler", "Sports"),
        ("guardiantx2", "Full-size"),
        ("hauler", "Vans & Trucks"),
        ("hellion", "SUVs & Off-road"),
        ("hemming", "Boats"),
        ("hermes", "Mid-size"),
        ("hustler", "Mid-size"),
        ("impaler5", "Muscle"),
        ("impaler6", "Muscle"),
        ("infernus2", "Sports"),
        ("inflatableflamingo", "Boats"),
        ("inflatabletowring", "Boats"),
        ("intruder", "Sedans"),
        ("iota", "Mid-size"),
        ("italirsx", "Sports"),
        ("jet", "Aircraft"),
        ("jet2", "Aircraft"),
        ("journey", "Vans & Trucks"),
        ("jubilee", "Mid-size"),
        ("jugular", "Sports"),
        ("kamacho", "SUVs & Off-road"),
        ("kayak", "Boats"),
        ("landstalker2", "SUVs & Off-road"),
        ("lasso", "Mid-size"),
        ("lazer", "Aircraft"),
        ("lectro", "Motorcycles"),
        ("lombike", "Motorcycles"),
        ("lowline", "Mid-size"),
        ("lurepredator", "Boats"),
        ("mallard", "Aircraft"),
        ("mambagt", "Mid-size"),
        ("mammatus", "Aircraft"),
        ("manana", "Classics"),
        ("manchez", "Motorcycles"),
        ("marquis", "Boats"),
        ("marshall", "Armoured"),
        ("maverick", "Aircraft"),
        ("mb210", "Full-size"),
        ("meritlx", "Mid-size"),
        ("mesa", "SUVs & Off-road"),
        ("metromule", "Vans & Trucks"),
        ("metrotrain2", "Trains"),
        ("minivan", "Vans & Trucks"),
        ("mobilityscooter", "Motorcycles"),
        ("montagne", "Full-size"),
        ("montagnepu", "Mid-size"),
        ("montagnexl", "Mid-size"),
        ("moocher", "Boats"),
        ("muckspreader", "Full-size"),
        ("mule", "Vans & Trucks"),
        ("neon", "Sports"),
        ("nepa", "Boats"),
        ("nightblade2", "Classics"),
        ("nimbe", "Compacts"),
        ("nimbus", "Aircraft"),
        ("outlaw", "Mid-size"),
        ("packer", "Vans & Trucks"),
        ("paragon", "Sports"),
        ("parkland", "Mid-size"),
        ("patriot3", "Armoured"),
        ("penumbra", "Sports"),
        ("penumbraff", "Sports"),
        ("phantom3", "Vans & Trucks"),
        ("phoenix", "Muscle"),
        ("picador", "Mid-size"),
        ("pmp700", "Mid-size"),
        ("polmav", "Aircraft"),
        ("pontoon", "Aircraft"),
        ("primo", "Sedans"),
        ("pulsebike", "Motorcycles"),
        ("quadtrailer", "Trailers"),
        ("ragno", "Compacts"),
        ("raiden", "Sports"),
        ("rancher", "SUVs & Off-road"),
        ("rebel", "SUVs & Off-road"),
        ("reblagts", "SUVs & Off-road"),
        ("reclaimer", "Mid-size"),
        ("reclaimerclassic", "Classics"),
        ("rentalbus", "Buses"),
        ("rhino", "Armoured"),
        ("rhode", "Boats"),
        ("riata", "Pickups"),
        ("riataclassic", "Pickups"),
        ("ridgway", "Mid-size"),
        ("riot", "Armoured"),
        ("ripley", "Mid-size"),
        ("rubble", "Utility & Farm"),
        ("ruiner", "Muscle"),
        ("rumpo", "Vans & Trucks"),
        ("sanchez", "Motorcycles"),
        ("sandking_4dr", "Pickups"),
        ("sandkingxt", "Pickups"),
        ("schafter3", "Sedans"),
        ("schafters", "Sedans"),
        ("schutzen", "Mid-size"),
        ("scorcher", "Motorcycles"),
        ("seacab", "Boats"),
        ("seaenchantress", "Boats"),
        ("seashark", "Boats"),
        ("seasparrow", "Aircraft"),
        ("sedna", "Compacts"),
        ("sentinelclassic2", "Classics"),
        ("sfb1000", "Compacts"),
        ("shamal", "Aircraft"),
        ("shasa", "Boats"),
        ("shifter", "Full-size"),
        ("shuttle", "Full-size"),
        ("skivvy", "Mid-size"),
        ("slamvan", "Vans & Trucks"),
        ("sovereign107", "Motorcycles"),
        ("speeder700gt", "Full-size"),
        ("speedo", "Vans & Trucks"),
        ("sprayer", "Full-size"),
        ("spreader", "Full-size"),
        ("spritz", "Boats"),
        ("squalo", "Boats"),
        ("stallion", "Classics"),
        ("stanier", "Sedans"),
        ("stanier55", "Sedans"),
        ("stanierg2", "Sedans"),
        ("stockade", "Vans & Trucks"),
        ("sugoi", "Mid-size"),
        ("sultan", "Sports"),
        ("sungrazer", "Mid-size"),
        ("supervolito", "Aircraft"),
        ("swamp", "Boats"),
        ("swift", "Aircraft"),
        ("taco", "Full-size"),
        ("tailgater2", "Sedans"),
        ("tankercar", "Full-size"),
        ("tao", "Boats"),
        ("telehandler", "Full-size"),
        ("tempesta", "Sports"),
        ("thrax", "Mid-size"),
        ("tiptruck", "Vans & Trucks"),
        ("torlan", "Boats"),
        ("toros", "Mid-size"),
        ("towtruck", "Vans & Trucks"),
        ("tractor2", "Utility & Farm"),
        ("traileradvert", "Trailers"),
        ("trailerbaggage1", "Trailers"),
        ("trailerbaggage2", "Trailers"),
        ("trailerboats1", "Trailers"),
        ("trailerboats2", "Trailers"),
        ("trailerboats3", "Trailers"),
        ("trailerboats4", "Trailers"),
        ("trailerboats5", "Trailers"),
        ("trailerbox", "Trailers"),
        ("trailercar", "Trailers"),
        ("trailerfood", "Trailers"),
        ("trailerfuel", "Trailers"),
        ("trailergenerator", "Trailers"),
        ("trailergooseneck", "Trailers"),
        ("trailerjetfuel", "Trailers"),
        ("trailerlivestock", "Trailers"),
        ("trailermotorbike", "Trailers"),
        ("trailers", "Trailers"),
        ("trailersmall", "Trailers"),
        ("trailersmoker", "Trailers"),
        ("trailertip", "Trailers"),
        ("traileruld1", "Trailers"),
        ("traileruld2", "Trailers"),
        ("trailerwyman", "Trailers"),
        ("train", "Trains"),
        ("traincar2", "Trains"),
        ("transgressor", "Mid-size"),
        ("tribike", "Compacts"),
        ("trotter", "Boats"),
        ("tulip", "Mid-size"),
        ("tulip2", "Mid-size"),
        ("valkyrie", "Aircraft"),
        ("vamos", "Mid-size"),
        ("vectre", "Mid-size"),
        ("verus", "Compacts"),
        ("vigero3", "Mid-size"),
        ("vitello", "Mid-size"),
        ("vivanite", "Vans & Trucks"),
        ("volatus", "Aircraft"),
        ("voyager", "Boats"),
        ("vstr", "Mid-size"),
        ("walton", "Mid-size"),
        ("wastelander", "Full-size"),
        ("wheelchair", "Compacts"),
        ("willard", "Mid-size"),
        ("windsor2", "Luxury"),
        ("woodland", "Mid-size"),
        ("wymankitcar", "Mid-size"),
        ("xls", "SUVs & Off-road"),
        ("yakuruna", "Boats"),
        ("yosemite", "Mid-size"),
        ("yosemite1500", "Mid-size"),
        ("youga2", "Full-size"),
        ("yougaxl", "Full-size"),
        ("zion2", "Mid-size"),
        ("zombieb", "Motorcycles"),
        ("zorrusso", "Mid-size"),
];

pub(crate) fn group_of(name: &str, size: f32) -> &'static str {
    let e = name.to_ascii_lowercase();
    if let Some(&(_, g)) = KNOWN.iter().find(|(n, _)| *n == e) {
        return g;
    }
    guess(&e, size)
}

fn has(e: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| e.contains(k))
}

fn guess(e: &str, size: f32) -> &'static str {
    if has(e, &["boat", "dinghy", "jetmax", "marquis", "seashark", "speeder", "squalo", "toro", "tantalus", "tug", "yacht", "sail", "kraken", "submersible"]) {
        return "Boats";
    }
    if has(e, &["buzzard", "frogger", "maverick", "savage", "valkyrie", "cargobob", "skylift", "annihilator", "supervolito", "swift", "havok", "hunter", "heli", "lazer", "besra", "hydra", "jet", "luxor", "shamal", "nimbus", "miljet", "titan", "cargoplane", "jumbo", "dodo", "mallard", "duster", "cuban", "mammatus", "velum", "microlight", "glider", "plane"]) {
        return "Aircraft";
    }
    if has(e, &["bike", "bati", "akuma", "faggio", "hakuchou", "sanchez", "pcj", "vader", "bagger", "daemon", "gargoyle", "scooter", "blazer", "enduro", "nightblade", "sovereign"]) {
        return "Motorcycles";
    }
    if has(e, &["trailer"]) {
        return "Trailers";
    }
    if has(e, &["police", "ambulance", "firetruk", "fire", "fbi", "sheriff", "pranger"]) {
        return "Emergency";
    }
    if has(e, &["rhino", "apc", "armored", "insurgent", "barrage", "chernobog", "khanjali", "scarab", "halftrack", "nightshark", "menacer", "riot", "marshall", "brigade"]) {
        return "Armoured";
    }
    if has(e, &["bus", "coach"]) {
        return "Buses";
    }
    if has(e, &["freight", "train", "tram"]) {
        return "Trains";
    }
    if has(e, &["caddy", "golfcart"]) {
        return "Golf carts";
    }
    if has(e, &["tractor", "dozer", "dump", "mixer", "forklift", "mower", "crane", "digger", "crusher", "tipper"]) {
        return "Utility & Farm";
    }
    if has(e, &["truck", "van", "boxville", "mule", "benson", "phantom", "packer", "pounder", "stockade"]) {
        return "Vans & Trucks";
    }
    if has(e, &["baller", "cavalcade", "granger", "landstalker", "patriot", "mesa", "dubsta", "huntley", "rocoto", "seminole", "serrano", "rebel", "kamacho"]) {
        return "SUVs & Off-road";
    }
    if has(e, &["pickup", "bison", "bobcat", "sandking", "contender", "caracara"]) {
        return "Pickups";
    }
    if has(e, &["stretch", "windsor", "cognoscenti", "limo"]) {
        return "Luxury";
    }
    if has(e, &["dominator", "phoenix", "ruiner", "gauntlet", "impaler", "buffalo", "duke", "faction"]) {
        return "Muscle";
    }
    if has(e, &["banshee", "comet", "elegy", "sultan", "infernus", "cheetah", "adder", "zentorno", "osiris", "entity", "turismo", "vacca", "jester", "massacro", "feltzer", "coquette", "penumbra"]) {
        return "Sports";
    }
    if has(e, &["peyote", "manana", "glendale", "emperor", "voodoo", "tornado", "buccaneer", "sabre", "stallion", "blade", "classic", "vintage"]) {
        return "Classics";
    }
    if has(e, &["sedan", "asea", "premier", "stanier", "washington", "fugitive", "oracle", "schafter", "tailgater", "asterope", "intruder", "primo", "regina", "stratum", "warrener"]) {
        return "Sedans";
    }
    if size >= 10.0 {
        return "Full-size";
    }
    if size <= 1.6 {
        return "Compacts";
    }
    "Mid-size"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_known_name_maps_to_a_listed_group() {
        for &(name, g) in KNOWN.iter() {
            assert!(GROUPS.contains(&g), "{name} -> {g} is not in GROUPS");
        }
    }

    #[test]
    fn table_is_sorted_and_lowercase() {
        for w in KNOWN.windows(2) {
            assert!(w[0].0 < w[1].0, "table not sorted or has a duplicate: {}", w[1].0);
        }
        assert!(KNOWN.iter().all(|&(n, _)| n == n.to_ascii_lowercase()));
    }

    #[test]
    fn unknown_names_fall_back_by_kind_then_size() {
        assert_eq!(guess("some_unknown_boat", 5.0), "Boats");
        assert_eq!(guess("mystery_van", 6.0), "Vans & Trucks");
        assert_eq!(guess("zzz", 12.0), "Full-size");
        assert_eq!(guess("zzz", 1.4), "Compacts");
    }
}
