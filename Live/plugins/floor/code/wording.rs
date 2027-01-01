//! What a prompt says: the names of tables and machines as a guest would say them, without the floor plan's numbers.
fn nice(s:&str)->String{
    let small=["of","the","or","and","to","in","on","a"];
    s.split_whitespace().enumerate().map(|(i,w)|{let l=w.to_lowercase();if i>0&&small.contains(&l.as_str()){return l}let mut c=l.chars();match c.next(){Some(f)=>f.to_uppercase().collect::<String>()+c.as_str(),None=>l.clone()}}).collect::<Vec<_>>().join(" ")
}
fn game(s:&str)->String{
    match s{"ROULETTE 00"=>"Roulette".into(),"ROULETTE 0"=>"European Roulette".into(),"HOLDEM LOW"=>"Texas Hold'em, low stakes".into(),"HOLDEM MIDDLE"=>"Texas Hold'em, middle stakes".into(),"HOLDEM HIGH"=>"Texas Hold'em, high stakes".into(),
        "ULTIMATE TEXAS HOLDEM"=>"Ultimate Texas Hold'em".into(),"JACKS OR BETTER 9/6"=>"Jacks or Better".into(),s=>nice(s)}
}
fn number(s:&str)->String{let d:Vec<char>=s.chars().collect();let mut o=String::new();for (i,c) in d.iter().enumerate(){if i>0&&(d.len()-i)%3==0{o.push(',')}o.push(*c)}o}
/// "05   /   BLACKJACK   /   $10 MIN   /   CHIPS" is "Blackjack   $10 minimum"; "PENTHOUSE KEY   /   00P2   /   CASH" is "Penthouse Key".
/// "Left    Next question       Right / E    Ask" as the small lines of the corner: what happens, and the button that does it (on the keyboard its key).
pub fn hints(keys:&str)->Vec<(String,Option<crate::screen::Btn>)>{
    let k=keys.replace("   /   ","        ").replace("  /  "," / ");
    let t:Vec<&str>=k.split("    ").map(str::trim).filter(|w|!w.is_empty()).collect();
    let button=|w:&str|{let w=w.to_lowercase();if w.contains("right"){Some(crate::screen::Btn::Right)}else if w.contains("left"){Some(crate::screen::Btn::Left)}else{None}};
    if t.len()>=2&&t.len()%2==0&&t.chunks(2).all(|c|button(c[0]).is_some()){t.chunks(2).map(|c|(c[1].to_string(),button(c[0]))).collect()}else if t.is_empty(){vec![]}else{vec![(t.join("   "),None)]}
}
pub fn plain(title:&str)->String{
    let parts:Vec<&str>=title.split(" / ").map(|s|s.trim()).filter(|s|!s.is_empty()).collect();
    let code=|s:&str|s.len()<=5&&s.chars().any(|c|c.is_ascii_digit())&&s.chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit());
    let mut name=String::new();let mut stake=String::new();
    for p in parts{
        if code(p)||matches!(p.to_uppercase().as_str(),"CASH"|"CHIPS"){continue}
        if let Some(n)=p.strip_prefix('$'){let d:String=n.chars().take_while(|c|c.is_ascii_digit()).collect();stake=if p.contains("ANTE"){format!("${} ante and blind",number(&d))}else{format!("${} minimum",number(&d))};continue}
        if name.is_empty(){name=game(p)}
    }
    if name.is_empty(){return title.into()}if stake.is_empty(){name}else{format!("{name}   {stake}")}
}
#[cfg(test)]mod wording_tests{
    use super::*;
    #[test]fn as_a_guest_would_say_it(){
        for (a,b) in [("05   /   BLACKJACK   /   $10 MIN   /   CHIPS","Blackjack   $10 minimum"),("T02   /   BLACKJACK   /   $1000 MIN   /   CHIPS","Blackjack   $1,000 minimum"),("PENTHOUSE KEY    /    00P2    /    Cash","Penthouse Key"),("07   /   ROULETTE 00   /   $5 MIN   /   CHIPS","Roulette   $5 minimum"),
            ("16   /   ULTIMATE TEXAS HOLDEM   /   $10 ANTE + $10 BLIND","Ultimate Texas Hold'em   $10 ante and blind"),("B01   /   JACKS OR BETTER 9/6   /   CASH","Jacks or Better"),("HOUSE MONEY    /    04N2    /    Cash","House Money"),("15   /   HOLDEM HIGH   /   $2000 MIN   /   CHIPS","Texas Hold'em, high stakes   $2,000 minimum"),
            ("CHAMPAGNE TOWER    /    12L3    /    Cash","Champagne Tower"),("Resume Penthouse Key","Resume Penthouse Key")]{assert_eq!(plain(a),b)}
    }
}

#[cfg(test)]
mod corner{
    use super::*;
    #[test]fn the_corner_says_what_happens_and_then_the_key(){
        use crate::screen::Btn::{Left,Right};
        assert_eq!(hints("D-pad right  /  E    Talk"),[("Talk".to_string(),Some(Right))]);
        assert_eq!(hints("Left    Next destination       Right / E    Guide me"),[("Next destination".to_string(),Some(Left)),("Guide me".to_string(),Some(Right))]);
        assert_eq!(hints("D-pad Right or E   /   Join"),[("Join".to_string(),Some(Right))]);
        assert_eq!(hints("Approach the dealer"),[("Approach the dealer".to_string(),None)]);
        assert!(hints("").is_empty());
    }
}
