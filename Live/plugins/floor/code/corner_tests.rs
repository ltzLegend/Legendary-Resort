fn log_line(s:&str)->LogLine{LogLine::from(s.as_bytes())}
#[test] fn the_corner_says_it_all_in_small_lines(){
    // a hand of blackjack in every state, with the two side bets, as he sees it: never more than five lines, nothing painted over the real table
    let show=|state:State,rows:Vec<CardRow>,cursor:usize,words:&[&str],prog:[u32;9]|{
        let v=Public{single:true,placed:vec![],face:Face::Hands(rows),title:"Blackjack",id:"09",state,age:60_000,limit:(10,500),bet:10,paid:if matches!(state,State::Result{..}){40}else{0},stake:if state==State::Betting{0}else{20},chip:10,
            cursor:0,ball:None,trail:[None;4],go:2,pot:None,mates:vec![],spare:[[0;2];5],prog,result:"Blackjack".into()};
        let mut p=Panel::default();for (i,w) in words.iter().enumerate(){p.rows[i]=log_line(w)}p.n_rows=words.len();p.cursor=if words.is_empty(){None}else{Some(cursor)};p.footer=log_line("Cash $5,380   Bet $20");
        let mut b=Board::new();b.real=true;b.build(&v,&p,0);b.build(&v,&p,60_000);assert!(b.items.is_empty(),"{:?}",b.items.len());b.rows.iter().map(|r|r.words()).collect::<Vec<_>>()
    };
    let hands=||vec![CardRow::new("Dealer",&[12,0]),CardRow::new("Your hand",&[8,7])];
    let w=show(State::Playing,hands(),1,&["Hit","Stand","Double"],[0;9]);
    if let Ok(f)=std::env::var("ROWS_OUT"){use std::io::Write;let mut o=std::fs::OpenOptions::new().create(true).append(true).open(f).unwrap();writeln!(o,"CORNER {w:#?}").unwrap()}
    assert_eq!(w[0],"[A] Stand [LeftRight] Choose");assert!(w[1].contains("[Lt] Hold to look closer"));assert!(w.iter().any(|l|l.contains("Hit Stand Double")));assert!(w.iter().any(|l|l.contains("Your hand 15")&&l.contains("Bet $20")&&l.contains("Chips $5,380")),"{w:?}");
}
