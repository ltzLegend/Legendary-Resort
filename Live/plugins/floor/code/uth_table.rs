// Ultimate with everybody at the table (24 Dec 2026, the owner's words: "The cards once played goes under the chips that's on the play. If the player
// folds.. they get tossed up towards the dealer by the trips" and "Check player taps the table"). Whoever sits there has bets and two cards of his own
// out of the same deck and plays them in his turn, before or after the one who is being asked. What the hands do is written here; the rules, his money
// and his cards stay where they are.
/// Somebody else at the table: his chair, counted from the one who plays, his cards, his bets.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Mate{pub seat:u8,pub cards:[u8;2],pub ante:u32,pub trips:u32,/** five dollars on the progressive, or nothing */pub prog:u32}
/// Which chairs of the table somebody sits in, the first chair in the lowest bit (adapter.rs tells it every frame).
pub(crate) static SITTING:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
/// Who sits beside the one who plays, counted from his own chair: the envy asks for their hands.
pub(crate) fn neighbours16()->u8{
 #[cfg(test)]let chair=4u8;#[cfg(not(test))]let chair=crate::adapter::viewer_seat().unwrap_or(3);
 let s=SITTING.load(std::sync::atomic::Ordering::Relaxed);(1..6usize).filter(|&i|s>>chair_index(chair,i)&1==1).fold(0,|a,i|a|1<<(i-1))
}
fn pips(c:u8)->u32{let r=(c&15) as u32;if r==1{14}else{r}}
/// Before the board he raises with what the books say: a pair of threes or better, an ace, a good king, queen or jack.
fn raises(c:[u8;2])->bool{
 let (a,b)=(pips(c[0]).max(pips(c[1])),pips(c[0]).min(pips(c[1])));let suited=c[0]>>4==c[1]>>4;
 if a==b{return a>2}match a{14=>true,13=>b>=5||suited&&b>=2,12=>b>=8||suited&&b>=6,11=>b==10||suited&&b>=8,_=>false}
}
/// What his two cards make of the board that the board has not by itself.
fn helped(c:[u8;2],board:&[u8])->bool{
 use resort_games::poker::{best,Class};let mut all=board.to_vec();all.extend(c);let v=best(&all).class();
 let mut n=[0u8;15];for &b in board{n[pips(b) as usize]+=1}let own=match (0..15).map(|k|n[k]).max(){Some(2)=>if n.iter().filter(|q|**q==2).count()>1{Class::TwoPair}else{Class::Pair},Some(3)=>Class::Trips,Some(4)=>Class::Quads,_=>Class::HighCard};
 v>own&&(v>Class::Pair||c.iter().any(|&q|board.iter().any(|&b|pips(b)==pips(q)))||pips(c[0])==pips(c[1]))
}
/// After the first three he bets with a pair of his own, or one card short of a high flush.
fn doubles(c:[u8;2],board:&[u8])->bool{
 if helped(c,board)&&pips(c[0])+pips(c[1])>4{return true}
 (0..4u8).any(|s|{let mine=c.iter().filter(|&&q|q>>4==s);mine.clone().count()+board.iter().filter(|&&q|q>>4==s).count()>=4&&mine.map(|&q|pips(q)).max().unwrap_or(0)>=10})
}
/// At the end: once the ante with anything that plays, or with a king or an ace; else he throws them away.
fn stays(c:[u8;2],board:&[u8])->bool{helped(c,board)||pips(c[0]).max(pips(c[1]))>=13}
/// In which street he puts his Play bet, as far as the board is known: 0 before it, 1 after three cards, 2 at the end; 3 he folds; none: he has only checked so far.
pub fn moves_of(c:[u8;2],board:&[u8])->Option<u8>{
 if c.contains(&0){return None}
 if raises(c){return Some(0)}if board.len()<3||board[..3].contains(&0){return None}
 if doubles(c,&board[..3]){return Some(1)}if board.len()<5||board.contains(&0){return None}
 Some(if stays(c,board){2}else{3})
}
/// What comes back to him on ante, blind, trips, play and the progressive, by the rules of the table.
pub fn comes_back(m:&Mate,house:[u8;2],board:&[u8],play:u32,folded:bool,meter:u32)->[u32;5]{
 let (c,ante,trips)=(m.cards,m.ante,m.trips);
 use resort_games::{poker::{best,Class},uth::{blind_odds,trips_odds}};
 let of=|two:[u8;2]|{let mut a=board.to_vec();a.extend(two);best(&a)};let (p,d)=(of(c),of(house));let mut r=[0;5];
 if m.prog>0{r[4]=resort_games::uth::progressive(best(&[c[0],c[1],board[0],board[1],board[2]]),m.prog,meter)}
 if trips>0{if let Some(o)=trips_odds(p){r[2]=trips+o.winnings(trips)}}
 if folded{return r}let open=d.class()>=Class::Pair;
 r[0]=if !open||p==d{ante}else if p>d{2*ante}else{0};
 if p>=d{r[1]=ante;r[3]=play;if p>d{r[1]+=blind_odds(p).map_or(0,|o|o.winnings(ante));r[3]+=play}}
 r
}
/// Who plays along in this round, and with what: the bets belong to the chair and the round, the cards to the deck.
fn company16(sitting:u8,chair:u8,round:u32,spare:[[u8;2];5])->Vec<Mate>{
 (1..6u8).filter(|&i|sitting>>chair_index(chair,i as usize)&1==1).map(|i|{
    let k=chair_index(chair,i as usize) as u32;let mut h=(round.wrapping_mul(0x9E37_79B1))^(k+1).wrapping_mul(0x85EB_CA77);h^=h>>15;h=h.wrapping_mul(0x2C1B_3C6D);h^=h>>12;
    Mate{seat:i,cards:spare[i as usize-1],ante:[10,20,20,30,50,20][(h%6) as usize],trips:[0,10,0,20,10][(h>>8) as usize%5],prog:[5,0,5][(h>>16) as usize%3]}
 }).collect()
}
#[cfg(test)]
mod company_tests{
 use super::*;use resort_games::{cards::card,uth::{self,Uth},core_lib::ChipBank,table::TableGame,wager::BetSlip};
 #[test]fn they_play_like_people_who_know_the_game(){
    assert!(raises([card(1,0),card(2,1)])&&raises([card(9,0),card(9,1)])&&raises([card(13,0),card(5,2)])&&raises([card(11,3),card(10,1)]));
    assert!(!raises([card(2,0),card(2,1)])&&!raises([card(9,0),card(7,0)])&&!raises([card(12,0),card(5,0)])&&!raises([card(13,0),card(4,2)]));
    // a pair on the board alone is not his; one of his cards makes it his
    let b=[card(9,0),card(9,1),card(4,2)];assert!(!doubles([card(8,0),card(7,1)],&b));assert!(doubles([card(9,2),card(7,1)],&b));assert!(doubles([card(4,3),card(7,1)],&b));
    assert!(doubles([card(10,0),card(3,0)],&[card(6,0),card(2,0),card(13,1)]));assert!(!doubles([card(8,0),card(3,0)],&[card(6,0),card(2,0),card(13,1)]));
    assert_eq!(moves_of([card(8,0),card(3,1)],&[0;5]),None);assert_eq!(moves_of([0,0],&[0;5]),None);
    assert_eq!(moves_of([card(8,0),card(3,1)],&[card(9,0),card(5,1),card(13,2),card(11,3),card(1,0)]),Some(3));
 }
 #[test]fn what_comes_back_is_what_the_rules_pay(){
    let mut kinds=[0u32;4];let mut said=[0u32;4];
    for seed in 0..4000u64{
       let mut g=Uth::new(seed);let mut slip=BetSlip::default();slip.add(&uth::SPOTS[0],20,uth::LIMITS).unwrap();slip.add(&uth::SPOTS[1],10,uth::LIMITS).unwrap();slip.add(&uth::SPOTS[2],5,uth::LIMITS).unwrap();g.meter=25_000;let mut bank=ChipBank::new(1000);g.start(&slip);
       let mut all:Vec<u8>=g.player.iter().chain(&g.dealer).chain(&g.board).copied().chain(g.others.iter().flatten().copied()).collect();all.sort();all.dedup();assert_eq!(all.len(),19,"one card twice");
       let path:&[u8]=[&[uth::BET4][..],&[uth::CHECK,uth::BET2],&[uth::CHECK,uth::CHECK,uth::BET1],&[uth::CHECK,uth::CHECK,uth::FOLD]][seed as usize%4];for &id in path{g.act(&mut bank,id).unwrap();}
       let m=Mate{seat:1,cards:g.player,ante:g.ante,trips:g.trips,prog:g.prog};let r=comes_back(&m,g.dealer,&g.board,g.play,g.folded,g.meter);assert_eq!(r.iter().sum::<u32>(),g.returned(),"{seed}");
       for c in g.others{said[moves_of(c,&g.board).unwrap() as usize]+=1}for i in 0..4{kinds[i]+=(r[i]>0) as u32}
    }
    println!("bets before the board, after three, at the end, folds: {said:?}; something back {kinds:?}");
    // the books: about 38 of 100 raise before the board, 15 to 20 give up at the end
    let n=20000.;assert!((0.30..0.45).contains(&(said[0] as f32/n))&&(0.08..0.30).contains(&(said[3] as f32/n))&&said[1]>1500&&said[2]>1500,"{said:?}");
 }
 #[test]fn the_company_is_the_same_all_through_a_round(){
    let deck=[[17,18],[19,20],[21,22],[23,24],[25,26]];let a=company16(0b100001,3,7,[[0;2];5]);let b=company16(0b100001,3,7,deck);
    assert_eq!(a.len(),2);assert!(a.iter().zip(&b).all(|(x,y)|(x.seat,x.ante,x.trips,x.prog)==(y.seat,y.ante,y.trips,y.prog)&&x.cards==[0,0]&&y.cards==deck[y.seat as usize-1]));
    // he himself is never his own neighbour
    assert!(company16(0xFF,3,1,deck).iter().all(|m|chair_index(3,m.seat as usize)!=2));assert_eq!(company16(0b100,3,1,deck).len(),0);
 }
}
