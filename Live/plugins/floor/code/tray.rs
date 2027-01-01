//! Presentation data for the cashier, dealers and bet spots. No cash calls.
//! All counts are an equivalent breakdown of a value balance, not a second purse.
use crate::chips::{DENOMINATIONS,Colour,Error,Wheel,LIMIT};
pub const STACK:u64=20;
// Ordered in exactly the same way as the ledger (high to low).
pub const VALUE:[&str;10]=[
    "cash_2500000_royal","cash_0500000_cacao","cash_0100000_tangerine","cash_0050000_amethyst",
    "cash_0010000_onyx","cash_0002500_emerald","cash_0000500_scarlet","cash_0000250_rose",
    "cash_0000100_pearl","cash_0000050_canary"
];
pub fn wheel_name(c:Colour)->&'static str{
    use Colour::*;
    match c{White=>"wheel_white",Orange=>"wheel_orange",Salmon=>"wheel_salmon",
            Blue=>"wheel_blue",Green=>"wheel_green",Aqua=>"wheel_aqua"}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Pack {pub counts:[u64;10]}
impl Pack {
    // Suggested mixes for opening a table. A compact breakdown is used for
    // change or unusual denominations. Repeating a preview issues nothing.
    pub fn issue(cents:u64)->Result<Self,Error>{
        if cents==0 || cents%50!=0{return Err(Error::Invalid)}
        if cents>LIMIT{return Err(Error::Limit)}
        let counts=match cents{
            10_000=>[0,0,0,0,0,2,10,0,0,0],
            50_000=>[0,0,0,0,3,7,5,0,0,0],
            100_000=>[0,0,0,0,7,10,10,0,0,0],
            200_000=>[0,0,0,2,8,8,0,0,0,0],
            500_000=>[0,0,2,4,8,8,0,0,0,0],
            _=>{let mut left=cents;DENOMINATIONS.map(|unit|{let count=left/unit;left%=unit;count})}
        };
        let pack=Self{counts};
        if pack.total()!=Some(cents){return Err(Error::Invalid)}
        Ok(pack)
    }
    pub fn total(&self)->Option<u64>{
        self.counts.into_iter().zip(DENOMINATIONS)
            .try_fold(0u64,|sum,(n,unit)|sum.checked_add(n.checked_mul(unit)?))
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Piece {
    pub model:&'static str,pub count:u8,pub column:u8,pub base_microns:u32
}
#[derive(Debug,Clone,Copy,Default,PartialEq,Eq)]
pub struct Summary {pub columns:u8,pub chips:u64,pub offscreen:u64}
fn stack(name:&'static str,count:u64,max:u8,state:&mut Summary,emit:&mut impl FnMut(Piece)){
    let mut left=count;
    while left!=0 && state.columns<max{
        let mut n=left.min(STACK);
        left-=n;
        let mut base=0;
        for size in [20,10,5,1]{
            while n>=size{
                emit(Piece{model:name,count:size as u8,column:state.columns,base_microns:base});
                n-=size;state.chips+=size;base+=3300*size as u32;
            }
        }
        state.columns+=1;
    }
    state.offscreen+=left;
}
// At most five 45 mm lanes fit on the small transfer mat used for a single
// transaction. Always display the full value, even when showing a sample.
pub fn show(pack:Pack,max:u8,mut emit:impl FnMut(Piece))->Result<Summary,Error>{
    if pack.total().is_none_or(|v|v>LIMIT){return Err(Error::Limit)}
    let mut state=Summary::default();
    for (name,n) in VALUE.into_iter().zip(pack.counts){stack(name,n,max,&mut state,&mut emit)}
    Ok(state)
}
pub fn colours(w:Wheel,max:u8,mut emit:impl FnMut(Piece))->Summary{
    let mut state=Summary::default();
    stack(wheel_name(w.colour),w.count as u64,max,&mut state,&mut emit);
    state
}

// Cashier only. Relative to CASH_nn_PASS in its local frame. U goes right,
// V goes from guest to teller and H goes up. Interpolate V on the mat.
// The pass marker is 5.5 mm above the felt. All dimensions are micrometres.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Slide {
    pub piece: Piece,
    pub u: i32, pub v_staff: i32, pub v_guest: i32, pub h: i32,
}

/// Preflight before emitting. Never display a partial transaction as complete.
/// Try this on an approved pack only. Never retry a payment on a display error.
pub fn cashier_pass(pack: Pack, mut emit: impl FnMut(Slide)) -> Result<Summary, Error> {
    let plan = show(pack, 5, |_| {})?;
    if plan.columns == 0 { return Err(Error::Invalid) }
    if plan.offscreen != 0 { return Err(Error::Limit) }
    show(pack, 5, |piece| {
        let centre = i32::from(plan.columns - 1) * 25_000;
        emit(Slide {
            piece,
            u: centre - i32::from(piece.column) * 50_000,
            v_staff: 115_000,
            v_guest: -98_000,
            h: piece.base_microns as i32 - 5_500,
        });
    })
}

