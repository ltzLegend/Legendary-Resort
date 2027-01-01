// How the dealer's hands hold things: knuckle, middle and last joint of every finger, and the thumb brought to meet them
// (puppet/hand.py works the thumbs out).
/// Loosely closed beside the chip rack.
pub const REST:Hold=Hold{curl:[[28.,42.,22.],[36.,50.,27.],[41.,55.,30.],[42.,54.,30.]],thumb:[2.,20.,-2.,22.,22.],tip:[0.35,0.65,0.]};
/// Fingertips on the next card.
pub const FLAT:Hold=Hold{curl:[[17.,20.,8.],[19.,23.,9.],[25.,27.,12.],[29.,29.,14.]],thumb:[4.,16.,14.,18.,16.],tip:[0.5,0.5,0.]};
/// Index and middle finger on the next card, the others lie back over the front of the shoe.
pub const COVER:Hold=Hold{curl:[[24.,20.,8.],[23.,20.,8.],[18.,24.,12.],[14.,20.,9.]],thumb:[4.,16.,14.,18.,16.],tip:[0.5,0.5,0.]};
/// A card between thumb and two fingers.
pub const PINCH:Hold=Hold{curl:[[50.,36.,16.],[52.,41.,18.],[56.,50.,24.],[58.,52.,26.]],thumb:[-35.,30.6,14.,23.5,-6.],tip:[0.38,0.27,0.35]};
/// About to take something, or just let go.
pub const OPEN:Hold=Hold{curl:[[30.,28.,12.],[33.,33.,13.],[39.,40.,17.],[42.,42.,18.]],thumb:[-35.,33.9,19.2,26.6,-6.],tip:[0.42,0.33,0.25]};
/// The index finger straight, the others closed under it.
pub const POINT:Hold=Hold{curl:[[14.,5.,3.],[60.,94.,46.],[67.,97.,48.],[70.,92.,46.]],thumb:[-26.1,22.8,2.9,17.4,13.8],tip:[1.,0.,0.]};
