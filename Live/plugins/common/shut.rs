// Rooms with closed walls between them (27 December 2026), in the site's own metres: x from, to, d from, to, z from, to.
// While he is in one of them, the real lamps of the others stay away: behind a wall nobody sees them, but their shadows cost the card as much as the ones he sees.
// In the open, in the arcade and in the gallery every room keeps its lamps, for its windows and its open doors.
pub const SHUT: [[f32; 6]; 13] = [
    [-60.5, -47.6, 43.0, 70.6, 4.0, 12.0],    // 0 THE BOARD
    [-70.0, -54.4, 71.6, 89.4, 4.0, 12.0],    // 1 the steakhouse
    [-68.0, -56.2, 89.8, 111.2, 4.0, 12.0],   // 2 the night club
    [-67.0, -52.2, 112.2, 137.5, 4.0, 12.0],  // 3 the boutique
    [-59.7, -52.6, 143.0, 150.4, 4.0, 12.0],  // 4 the barber
    [-70.0, -57.2, 152.0, 170.0, 4.0, 12.0],  // 5 the chapel
    [9.3, 30.8, 0.9, 12.5, 6.6, 12.6],        // 6 the spa
    [18.7, 30.9, 20.3, 32.7, 6.6, 12.6],      // 7 the gym
    [-20.0, 20.0, -26.5, 8.0, 1.5, 6.9],      // 8 the lower lobby
    [-9.2, 9.2, 8.0, 25.5, 6.6, 12.6],        // 9 the upper lobby
    [43.0, 112.0, -14.0, 32.0, 6.6, 11.9],    // 10 the casino floor
    [-75.0, -46.0, 82.0, 117.0, 26.0, 31.1],  // 11 the penthouse and its terrace: the violet and the warm lamps of the bar above shone through its ceiling (29 December 2026)
    [-75.0, -46.0, 82.0, 120.0, 31.1, 40.0],  // 12 the Sky Bar over it
];
pub fn ground(x: f32, y: f32, z: f32) -> [f32; 3] { let (a, b) = (x + 116.05, y - 3119.125); [a * 0.939_692_6 - b * 0.342_020_1, -(a * 0.342_020_1 + b * 0.939_692_6), z] }
pub fn shut(p: [f32; 3]) -> Option<usize> { SHUT.iter().position(|b| (0..3).all(|k| p[k] >= b[2 * k] && p[k] <= b[2 * k + 1])) }
/// Both stand in a closed room, and not in the same one. The two lobbies are one house: the grand stair joins them.
pub fn apart(him: [f32; 3], lamp: [f32; 3]) -> bool { match (shut(him), shut(lamp)) { (Some(a), Some(b)) => a != b && !(a.min(b) == 8 && a.max(b) == 9), _ => false } }
/// He is down at the pools and the thing stands before the house, with the whole house between them (the plants and palms of the drive alone are three hundred things).
pub fn behind(him: [f32; 3], p: [f32; 3]) -> bool { him[0] > -52.0 && him[0] < 100.0 && him[1] > 34.0 && him[1] < 190.0 && him[2] < 9.0 && p[1] < -22.0 && p[0] > -72.0 && p[0] < 72.0 }
