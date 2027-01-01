//! Where the table stands and how big it is: the game's own blue pool table, read from its shape on 22 Dec 2026.
use crate::balls::*;
/// Half sizes to the noses, the balls (7 cm across, larger than life), the mouths between the noses, and the holes behind them. The corner
/// mouths of the shape are 124 mm wide; the balls are let through a little more.
pub const MEASURE:Measure=Measure{half_long:1.2300,half_wide:0.6167,ball:0.035,corner:0.133,side:0.152,corner_back:0.099,corner_hole:0.071,side_back:0.068,side_hole:0.065};
/// Heights over the table's feet: cloth, noses, top of the white frame.
pub const CLOTH:f32=0.7566;pub const NOSE:f32=0.775;pub const FRAME:f32=0.791;
/// The frame's outer half sizes, and how deep a ball falls before it is out of sight.
pub const OUT_LONG:f32=1.440;pub const OUT_WIDE:f32=0.825;pub const DEEP:f32=0.14;
