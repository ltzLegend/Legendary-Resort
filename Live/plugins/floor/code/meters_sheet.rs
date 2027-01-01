// Made by meters61/atlas.py: where every figure and word is in meters.bin (left edge of its cell, its own width).
pub const SHEET:(usize,usize)=(1064,240);pub const CELL:f32=96.;pub const CAP:f32=68.;pub const PAD:f32=14.;
pub const BOLD:&[(char,u16,u16)]=&[('0',1,38),('1',67,38),('2',133,38),('3',199,38),('4',265,38),('5',331,38),('6',397,38),('7',463,38),('8',529,38),('9',595,38),('$',661,36),(',',725,18),('.',771,18),('-',817,24)];
pub const LAMP:&[(char,u16,u16)]=&[('0',1,36),('1',65,36),('2',129,36),('3',193,36),('4',257,36),('5',321,36),('6',385,36),('7',449,36),('8',513,36),('9',577,36),('.',641,13),(',',682,13),('-',723,36)];
pub const WORDS:&[(&str,u16,u16)]=&[("CREDIT",1,191),("BET",208,96),("WIN",320,105),("CREDITS",441,223),("WINNER PAID",680,367)];
