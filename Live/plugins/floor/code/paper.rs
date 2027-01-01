// The bank note and the ticket at the machine he plays, as things one sees (the owner, 24 Dec 2026: "There's no animation for putting in cash
// at the slots, there's no animation when a ticket comes out"). A note comes up from his side, its short edge finds the slot, and the machine
// pulls it in; a ticket is printed out bit by bit, waits, and goes to him when he takes it. The places are the same on every cabinet: right of
// the reels the bills go in, left of them the ticket comes out (contacts of the Marquee and Heritage cabinets).
const NOTE:u64=0xCA4E518498614264;/*NOTE*/
const TICKET:u64=0x335D1AB9B2A8BC93;/*TICKET*/
/// Metres from the middle of the reels: to the guest's right, toward him, up.
const BILL_AT:[f32;3]=[0.205,0.141,-0.434];const TICKET_AT:[f32;3]=[-0.205,0.141,-0.434];
/// Half the length of a note and of a ticket: they go in lengthwise.
const HALF:f32=0.078;
#[derive(Clone,Copy,Debug,PartialEq)]
pub(crate) enum Paper{/** a note, or a ticket, goes in: how far, 0 to 1 */In(bool,f32),/** the ticket is printed */Out(f32),/** and hangs there */Waits}
/// Where the sheet is: beside the reels, toward him, up, how far its front hangs down; nothing when it is inside or gone.
fn sheet(p:Paper)->Option<([f32;3],f32)>{
 let soft=|t:f32|{let t=t.clamp(0.,1.);t*t*(3.-2.*t)};
 match p{
    Paper::In(_,u)=>{
       if u>=0.70{return None}
       // from his side to the slot, then in with a steady pull
       let a=soft(u/0.34);let pull=((u-0.36)/0.32).clamp(0.,1.);
       let out=HALF+0.012+0.30*(1.-a)-pull*(2.*HALF+0.02);
       Some(([BILL_AT[0]+0.05*(1.-a),BILL_AT[1]+out,BILL_AT[2]+0.004-0.13*(1.-a)*(1.-a)],0.10+0.35*(1.-a)))
    }
    // the printer moves it on line by line
    Paper::Out(u)=>{let u=((u-0.12)/0.80).clamp(0.,1.);if u<=0.{return None}let steps=9.;let k=(u*steps).floor();let f=(u*steps-k).clamp(0.,1.);let u=((k+soft(f*1.8))/steps).min(1.);Some(([TICKET_AT[0],TICKET_AT[1]-HALF+0.004+u*(2.*HALF-0.030),TICKET_AT[2]+0.004],0.06+0.10*u))}
    Paper::Waits=>Some(([TICKET_AT[0],TICKET_AT[1]+HALF-0.026,TICKET_AT[2]+0.004],0.16)),
 }
}
/// The ticket on its way to his pocket.
fn taken(u:f32)->Option<([f32;3],f32)>{if u>=1.{return None}let e=u*u*(3.-2.*u);Some(([TICKET_AT[0]+0.05*e,TICKET_AT[1]+HALF-0.026+0.34*e,TICKET_AT[2]+0.004+0.05*(e*3.14159).sin()-0.16*e*e],0.16+0.3*e))}
#[derive(Default)]
struct Papers{/** the game's own note: does its length lie along x, and must it be laid down */lies:Option<(bool,bool)>,asked:HashMap<u64,bool>,id:[Option<(u64,u64)>;2],shown:[bool;2],at:Option<([f32;3],[f32;3],[f32;3])>,last:Option<Paper>,go:Option<u32>,tries:[u8;2],told:bool}
static PAPERS:crate::display::Kept<RefCell<Papers>>=crate::display::Kept::one(||RefCell::new(Papers::default()));
/// One picture at the machine `id`: what its paper does now (nothing: it lies still or there is none).
pub(crate) fn paper(id:&str,p:Option<Paper>,now:u32){PAPERS.with(|q|{let Ok(mut q)=q.try_borrow_mut() else{return};let q=&mut *q;
 if NOTE==0||TICKET==0{return}
 if q.at.is_none(){q.at=crate::adapter::shot::before(id.as_bytes())}
 let Some((mid,right,out))=q.at else{return};
 // a ticket that hung there and is gone has been taken
 if q.last==Some(Paper::Waits)&&p.is_none(){q.go=Some(now)}q.last=p;
 let gone=q.go.map(|t|now.wrapping_sub(t) as f32/420.);if gone.is_some_and(|u|u>=1.)||p.is_some(){q.go=None}
 let want=match p{Some(p)=>sheet(p).map(|s|(matches!(p,Paper::In(false,_)),s)),None=>gone.filter(|u|*u<1.).and_then(taken).map(|s|(false,s))};
 // while he sits both are got ready, unseen
 for k in 0..2{if q.id[k].is_none()&&q.tries[k]<40{let key=if k==0{NOTE}else{TICKET};let mut r=Real{asked:&mut q.asked,early:false};if r.ready(key){q.tries[k]+=1;if let Some(i)=r.make(key,mid){r.show(i,false);q.id[k]=Some(i);q.shown[k]=false}}}}
 for k in 0..2{let Some(i)=q.id[k] else{continue};let mut r=Real{asked:&mut q.asked,early:false};
    match want.filter(|w|(k==0)==w.0){
       Some((_,([a,n,z],dip)))=>{
          let at=std::array::from_fn(|j|mid[j]+right[j]*a+out[j]*n+if j==2{z}else{0.});
          // its length points out of the machine; the front hangs a little
          let w=world(add3(at,out));let v=world(at);let yaw=(-(w[0]-v[0])).atan2(w[1]-v[1]);
          if k==0{
             // the game's own note may be made lying along either axis, or standing
             let (long_x,stands)=*q.lies.get_or_insert_with(||{#[repr(C,align(16))]struct Four([f32;4]);let (mut lo,mut hi)=(Four([0.;4]),Four([0.;4]));call(0x2FAB58182347222A,&[NOTE,&mut lo as *mut Four as u64,&mut hi as *mut Four as u64]);
                let d:[f32;3]=std::array::from_fn(|j|hi.0[j]-lo.0[j]);message(c"Floor41 the note has been measured");(d[0]>d[1].max(d[2]).min(d[0]+d[1]),d[2]>d[1].min(d[0])*2.)});
             let lay=if stands{1.5708}else{0.};
             r.put(i,at,if long_x{[lay,dip,yaw+1.5708]}else{[lay-dip,0.,yaw]});
          }else{r.put(i,at,[-dip,0.,yaw])}if !q.shown[k]{r.show(i,true);q.shown[k]=true}
       }
       None=>if q.shown[k]{r.show(i,false);q.shown[k]=false}
    }
 }
 if !q.told&&q.id.iter().all(|i|i.is_some()){q.told=true;message(c"Floor41 the note and the ticket are ready")}
})}
/// He leaves the machine.
pub(crate) fn no_paper(){PAPERS.with(|q|if let Ok(mut q)=q.try_borrow_mut(){let q=&mut *q;let mut r=Real{asked:&mut q.asked,early:false};for i in q.id.iter_mut(){if let Some(i)=i.take(){r.toss(i)}}q.at=None;q.last=None;q.go=None;q.shown=[false;2];q.tries=[0;2];q.told=false})}
#[cfg(test)]mod paper_tests{use super::*;
 #[test]fn a_note_goes_in_and_a_ticket_comes_out(){
    // it starts on his side, its middle reaches the slot, and before the money counts it is inside
    let (a,_)=sheet(Paper::In(false,0.)).unwrap();let (b,_)=sheet(Paper::In(false,0.36)).unwrap();let (c,_)=sheet(Paper::In(false,0.69)).unwrap();
    assert!(a[1]>b[1]+0.25&&a[2]<b[2]-0.1);assert!((b[1]-BILL_AT[1]-HALF-0.012).abs()<1e-4);assert!(c[1]+HALF<BILL_AT[1]+0.02);assert!(sheet(Paper::In(true,0.8)).is_none());
    let mut last=-1.;for i in 0..=100{if let Some((p,_))=sheet(Paper::Out(i as f32/100.)){assert!(p[1]>=last-1e-6);last=p[1]}}let (w,_)=sheet(Paper::Waits).unwrap();assert!((w[1]-last).abs()<0.003,"{} {}",w[1],last);
    let (t,_)=taken(0.).unwrap();assert!((t[1]-w[1]).abs()<1e-4);assert!(taken(1.).is_none());
 }
}
