//! PE02 and cabana design references in local x, d and world height.
//! Beds mark the mattress centre. Chaises mark the measured recline root.
//! Ladders mark the water approach. None is a standing spawn point.
use super::{V, gap, square};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Bed, Chaise, Ladder }

pub const CONTACTS: [(&str, Kind, V); 53] = [
    ("C01", Kind::Bed, [-3.8989, 99.5185, 5.0900]),
    ("C02", Kind::Bed, [0.3437, 105.9068, 5.0900]),
    ("C03", Kind::Bed, [4.4790, 113.0378, 5.0900]),
    ("C04", Kind::Bed, [8.0669, 119.2441, 5.0900]),
    ("C05", Kind::Bed, [12.8647, 124.7904, 5.0900]),
    ("C06", Kind::Bed, [18.9221, 128.1229, 5.0900]),
    ("C07", Kind::Bed, [25.8942, 130.7121, 5.0900]),
    ("C08", Kind::Bed, [32.4132, 132.0674, 5.0900]),
    ("C09", Kind::Bed, [39.1796, 131.8312, 5.0900]),
    ("C10", Kind::Bed, [45.3999, 129.8447, 5.0900]),
    ("C11", Kind::Bed, [51.9540, 126.5011, 5.0900]),
    ("C12", Kind::Bed, [57.8834, 122.4223, 5.0900]),
    ("C13", Kind::Bed, [62.9272, 117.6668, 5.0900]),
    ("C14", Kind::Bed, [67.3589, 111.5609, 5.0900]),
    ("C15", Kind::Bed, [77.3616, 90.8178, 5.0900]),
    ("C16", Kind::Bed, [78.6279, 83.0255, 5.0900]),
    ("C17", Kind::Bed, [79.5498, 74.9019, 5.0900]),
    ("C18", Kind::Bed, [93.6492, 139.8193, 5.0900]),
    ("C19", Kind::Bed, [97.6344, 132.2137, 5.0900]),
    ("C20", Kind::Bed, [100.9522, 124.6964, 5.0900]),
    ("C21", Kind::Bed, [103.6686, 117.4975, 5.0900]),
    ("C22", Kind::Bed, [106.4487, 108.8128, 5.0900]),
    ("C23", Kind::Bed, [108.1538, 100.9836, 5.0900]),
    ("C24", Kind::Bed, [108.9841, 92.2297, 5.0900]),
    ("C25", Kind::Bed, [109.0131, 83.6525, 5.0900]),
    ("C26", Kind::Bed, [108.9174, 76.1238, 5.0900]),
    ("C27", Kind::Bed, [45.3600, 59.1700, 5.0900]),
    ("C28", Kind::Bed, [52.1640, 56.1100, 5.0900]),
    ("C29", Kind::Bed, [58.9680, 55.3450, 5.0900]),
    ("C30", Kind::Bed, [65.7720, 56.1100, 5.0900]),
    ("C31", Kind::Bed, [72.5760, 59.1700, 5.0900]),
    ("W1", Kind::Bed, [79.7729, 134.7286, 5.0300]),
    ("W2", Kind::Bed, [73.0718, 143.4534, 5.0300]),
    ("W3", Kind::Bed, [65.4157, 150.3956, 5.0300]),
    ("W4", Kind::Bed, [-21.9138, 132.0916, 5.0300]),
    ("W5", Kind::Bed, [-11.8850, 145.0723, 5.0300]),
    ("LA0", Kind::Ladder, [26.6754, 77.2663, 4.0500]),
    ("LA1", Kind::Ladder, [6.4800, 63.8700, 4.0500]),
    ("TA-1", Kind::Chaise, [15.3282, 63.6419, 4.3526]),
    ("TA-2", Kind::Chaise, [17.1110, 63.8896, 4.3526]),
    ("LB", Kind::Ladder, [47.6010, 70.4774, 4.0500]),
    ("TB-1", Kind::Chaise, [60.0403, 82.1877, 4.3526]),
    ("TB-2", Kind::Chaise, [58.2586, 82.4437, 4.3526]),
    ("LC", Kind::Ladder, [-22.8543, 60.9501, 4.0500]),
    ("TC-1", Kind::Chaise, [-11.7419, 65.4097, 4.3526]),
    ("TC-2", Kind::Chaise, [-13.5217, 65.6787, 4.3526]),
    ("LN", Kind::Ladder, [30.1991, 138.0110, 4.0500]),
    ("LE2", Kind::Ladder, [96.1002, 120.9204, 4.0500]),
    ("LS2", Kind::Ladder, [15.2120, 169.9781, 4.0500]),
    ("TL-1", Kind::Chaise, [-23.3779, 143.4715, 4.3526]),
    ("TL-2", Kind::Chaise, [-24.4981, 142.0625, 4.3526]),
    ("TL-3", Kind::Chaise, [-25.4565, 140.8571, 4.3526]),
    ("TL-4", Kind::Chaise, [-26.5767, 139.4482, 4.3526]),
];

// Extend the outdoor tick only near a measured destination. This cannot
// create an actor, reserve a seat or bypass the dry-lane arrival rules.
pub fn nearby(player: V) -> bool {
    (2.8..6.4).contains(&player[2]) &&
        CONTACTS.iter().any(|&(_, _, q)| gap(player, q) <= square(12.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shore;
    #[test]
    fn all_lagoon_and_cabana_contacts_are_in_range() {
        for (i, &(id, _, p)) in CONTACTS.iter().enumerate() {
            assert!(!CONTACTS[..i].iter().any(|&(prev, _, _)| prev == id));
            assert!(shore::near(p), "{id}");
            assert!(!shore::near([p[0], p[1], 12.03]));
        }
        for (kind, count) in [(Kind::Bed,36), (Kind::Chaise,10), (Kind::Ladder,7)] {
            assert_eq!(CONTACTS.iter().filter(|v|v.1 == kind).count(),count);
        }
    }
    #[test]
    fn extension_does_not_turn_the_whole_map_into_a_deck() {
        assert!(shore::near([15.21,170.,4.45]));
        assert!(!shore::near([75.,170.,4.45]));
        assert!(!shore::near([15.,170.,7.03]));
        assert!(!shore::near([f32::NAN,170.,4.45]));
    }
}
