//! The 64-bit names of the things he holds (MurmurHash3 of the model name, as the game keeps them). Made by gen_keys.py.
pub fn key(n: &str) -> u64 { match n {
    "legendary_152_shaker_aqua" => 0x5EAFA0223875BD44,
    "legendary_152_shaker_coral" => 0x9999094378DF7DFA,
    "legendary_152_shaker_ink" => 0x9D9F42B1D6E645C4,
    "prop_am_barbell_deadlift_urethane_01a" => 0xE743621E8628E36D,
    "prop_am_drink_champagne_01a" => 0xEBE5CB2B869E8D5D,
    "prop_am_drink_cocktail_03a" => 0x1D05B967CD798C17,
    "prop_am_dumbbell_01c" => 0xFDA8F00F63A87C43,
    "prop_am_glass_brandy_01a" => 0x1C0C3C2EFB1AFA0A,
    _ => 0,
} }
