//! The ticket book: every cent on a machine, in its printer or on a ticket. A port of the first offline ticket model
//! (source/Tickets/tickets.js on the review branch): the same record, the same operations, the same refusals, so
//! there is one set of rules and not two. Two differences, both because this runs in the game:
//!   - cash is the character's wallet, outside the book. The book counts what came in from it as bills (`inserted`)
//!     and what went back to it at a kiosk or the cashier (`redeemed`). Their balance check becomes
//!         credit + printer + unused tickets + paid + redeemed == inserted + won
//!   - the book is kept as a small text file with a check line, written whole each time.
//! Amounts are whole cents. A ticket's number identifies a claim, never its value.

pub const BILLS_CENTS: [i64; 3] = [2000, 10_000, 100_000];
const MAX: i64 = 9_007_199_254_740_991; // the largest amount their model accepts (a safe integer)

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Used { Insert, Kiosk, Cashier }

#[derive(Clone, Debug, PartialEq)]
pub struct Ticket { pub id: u32, pub from: String, pub amount: i64, pub used: Option<Used> }

#[derive(Clone, Debug, PartialEq)]
pub struct Last { pub at: String, pub bet: i64, pub win: i64, pub stops: Vec<u16> }

#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub version: u32,
    pub rev: u64,
    pub credit: i64,
    /// The machine holding the credit or the printed ticket. Nothing else can be used until it is cleared.
    pub at: Option<String>,
    pub printer: Option<Ticket>,
    pub tickets: Vec<Ticket>,
    pub meters: [f64; 4],
    pub paid: i64,
    pub won: i64,
    pub spins: u64,
    pub inserted: i64,
    pub redeemed: i64,
    pub last: Option<Last>,
    /// A bill whose wallet debit was started and not confirmed: cents. Never spendable. See machine.rs.
    pub pending_bill: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Bill { amount: i64 },
    Spin { bet: i64, win: i64, stops: Vec<u16>, meters: [f64; 4] },
    Print,
    Take,
    Insert { id: u32 },
    Kiosk { id: u32 },
    Cashier { id: u32 },
}

fn valid(n: i64) -> bool { (0..=MAX).contains(&n) }
fn need(ok: bool, why: &str) -> Result<(), String> { if ok { Ok(()) } else { Err(why.to_string()) } }
const BAD: &str = "Invalid ticket record";

impl Book {
    pub fn new(seeds: [f64; 4]) -> Book {
        Book { version: 1, rev: 0, credit: 0, at: None, printer: None, tickets: Vec::new(), meters: seeds, paid: 0, won: 0, spins: 0, inserted: 0, redeemed: 0, last: None, pending_bill: 0 }
    }

    pub fn verify(&self) -> Result<(), String> {
        need(self.version == 1 && [self.credit, self.paid, self.won, self.inserted, self.redeemed, self.pending_bill].iter().all(|&n| valid(n)) && self.rev <= MAX as u64 && self.spins <= MAX as u64, BAD)?;
        need(self.meters.iter().all(|m| m.is_finite() && *m > 0.0), BAD)?;
        need(!(self.credit > 0 && self.printer.is_some()), BAD)?;
        need(self.at.is_none() == (self.credit == 0 && self.printer.is_none()), BAD)?;
        let check = |t: &Ticket, i: usize| need(t.id as usize == i + 1 && valid(t.amount) && t.amount > 0 && !t.from.is_empty() && !t.from.contains(char::is_whitespace), BAD);
        for (i, t) in self.tickets.iter().enumerate() { check(t, i)?; }
        let mut held = self.credit;
        if let Some(p) = &self.printer {
            check(p, self.tickets.len())?;
            need(self.at.as_deref() == Some(p.from.as_str()) && p.used.is_none(), BAD)?;
            held = held.checked_add(p.amount).ok_or(BAD)?;
        }
        for t in &self.tickets { if t.used.is_none() { held = held.checked_add(t.amount).ok_or(BAD)?; } }
        let left = held.checked_add(self.paid).and_then(|v| v.checked_add(self.redeemed)).ok_or(BAD)?;
        let right = self.inserted.checked_add(self.won).ok_or(BAD)?;
        need(valid(left) && left == right, "Balance check failed")
    }

    /// The whole operation or nothing: the caller saves the returned book before showing anything.
    pub fn apply(&self, at: &str, op: &Op) -> Result<Book, String> {
        self.verify()?;
        need(!at.is_empty() && !at.contains(char::is_whitespace), BAD)?;
        need(self.at.is_none() || self.at.as_deref() == Some(at), "Cash out at the previous machine first")?;
        need(self.printer.is_none() || matches!(op, Op::Take), "Take your printed ticket first")?;
        let mut s = self.clone();
        s.rev += 1;
        match op {
            Op::Bill { amount } => {
                need(BILLS_CENTS.contains(amount), "Invalid bill")?;
                s.inserted += amount;
                s.credit += amount;
            }
            Op::Spin { bet, win, stops, meters } => {
                need(valid(*bet) && *bet > 0 && *bet <= s.credit && valid(*win), "Invalid spin")?;
                s.credit = s.credit - bet + win;
                s.spins += 1;
                s.won += win;
                s.paid += bet;
                s.last = Some(Last { at: at.to_string(), bet: *bet, win: *win, stops: stops.clone() });
                s.meters = *meters;
            }
            Op::Print => {
                need(s.credit > 0, "No balance to print")?;
                s.printer = Some(Ticket { id: s.tickets.len() as u32 + 1, from: at.to_string(), amount: s.credit, used: None });
                s.credit = 0;
            }
            Op::Take => {
                let t = s.printer.take().ok_or("No ticket in the printer")?;
                s.tickets.push(t);
            }
            Op::Insert { id } | Op::Kiosk { id } | Op::Cashier { id } => {
                let i = (*id as usize).wrapping_sub(1);
                let t = s.tickets.get(i).filter(|t| t.id == *id && t.used.is_none()).cloned().ok_or("Ticket already used or missing")?;
                let how = match op { Op::Insert { .. } => Used::Insert, Op::Kiosk { .. } => Used::Kiosk, _ => Used::Cashier };
                s.tickets[i].used = Some(how);
                if how == Used::Insert { s.credit += t.amount; } else { s.redeemed += t.amount; }
            }
        }
        s.at = if s.printer.is_some() || s.credit > 0 { Some(at.to_string()) } else { None };
        s.verify()?;
        Ok(s)
    }

    /// Tickets the player holds and has not used, newest first.
    pub fn unused(&self) -> Vec<&Ticket> { self.tickets.iter().rev().filter(|t| t.used.is_none()).collect() }

    // ---- The file -----------------------------------------------------------------------

    pub fn to_text(&self) -> String {
        let mut t = String::from("LEGENDARY-SLOTS-BOOK 1\n");
        t += &format!("rev {}\ncredit {}\nat {}\ninserted {}\nredeemed {}\npaid {}\nwon {}\nspins {}\npending_bill {}\n", self.rev, self.credit, self.at.as_deref().unwrap_or("-"), self.inserted, self.redeemed, self.paid, self.won, self.spins, self.pending_bill);
        t += &format!("meters {:016x} {:016x} {:016x} {:016x}\n", self.meters[0].to_bits(), self.meters[1].to_bits(), self.meters[2].to_bits(), self.meters[3].to_bits());
        let used = |u: Option<Used>| match u { None => "-", Some(Used::Insert) => "insert", Some(Used::Kiosk) => "kiosk", Some(Used::Cashier) => "cashier" };
        match &self.printer { Some(p) => t += &format!("printer {} {} {}\n", p.id, p.from, p.amount), None => t += "printer -\n" }
        for k in &self.tickets { t += &format!("ticket {} {} {} {}\n", k.id, k.from, k.amount, used(k.used)); }
        if let Some(l) = &self.last { t += &format!("last {} {} {} {}\n", l.at, l.bet, l.win, l.stops.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(",")); }
        let sum = fnv(t.as_bytes());
        t += &format!("check {:016x}\n", sum);
        t
    }

    pub fn from_text(text: &str) -> Result<Book, String> {
        let body_end = text.rfind("check ").ok_or("The book has no check line")?;
        let want = u64::from_str_radix(text[body_end + 6..].trim(), 16).map_err(|_| "The book's check line is unreadable")?;
        need(fnv(text[..body_end].as_bytes()) == want, "The book was changed or cut short")?;
        let mut b = Book::new([1.0; 4]);
        let mut lines = text[..body_end].lines();
        need(lines.next() == Some("LEGENDARY-SLOTS-BOOK 1"), "Not a version 1 book")?;
        let int = |s: Option<&str>| s.and_then(|x| x.parse::<i64>().ok()).ok_or_else(|| BAD.to_string());
        for line in lines {
            let mut w = line.split(' ');
            match w.next() {
                Some("rev") => b.rev = int(w.next())? as u64,
                Some("credit") => b.credit = int(w.next())?,
                Some("at") => b.at = w.next().filter(|s| *s != "-").map(str::to_string),
                Some("inserted") => b.inserted = int(w.next())?,
                Some("redeemed") => b.redeemed = int(w.next())?,
                Some("paid") => b.paid = int(w.next())?,
                Some("won") => b.won = int(w.next())?,
                Some("spins") => b.spins = int(w.next())? as u64,
                Some("pending_bill") => b.pending_bill = int(w.next())?,
                Some("meters") => for m in b.meters.iter_mut() { *m = f64::from_bits(u64::from_str_radix(w.next().ok_or(BAD)?, 16).map_err(|_| BAD)?); },
                Some("printer") => { let id = w.next().ok_or(BAD)?; if id != "-" { b.printer = Some(Ticket { id: id.parse().map_err(|_| BAD)?, from: w.next().ok_or(BAD)?.to_string(), amount: int(w.next())?, used: None }); } }
                Some("ticket") => {
                    let id = w.next().and_then(|x| x.parse().ok()).ok_or(BAD)?;
                    let from = w.next().ok_or(BAD)?.to_string();
                    let amount = int(w.next())?;
                    let used = match w.next() { Some("-") => None, Some("insert") => Some(Used::Insert), Some("kiosk") => Some(Used::Kiosk), Some("cashier") => Some(Used::Cashier), _ => return Err(BAD.into()) };
                    b.tickets.push(Ticket { id, from, amount, used });
                }
                Some("last") => { let at = w.next().ok_or(BAD)?.to_string(); let bet = int(w.next())?; let win = int(w.next())?; let stops = w.next().unwrap_or("").split(',').filter(|s| !s.is_empty()).map(|s| s.parse().map_err(|_| BAD.to_string())).collect::<Result<Vec<u16>, _>>()?; b.last = Some(Last { at, bet, win, stops }); }
                _ => return Err(BAD.into()),
            }
        }
        b.verify()?;
        Ok(b)
    }
}

fn fnv(b: &[u8]) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; for &x in b { h ^= x as u64; h = h.wrapping_mul(0x0000_0100_0000_01b3); } h }

pub fn dollars(cents: i64) -> String {
    let (d, c) = (cents / 100, cents % 100);
    let s = d.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); } out.push(ch); }
    format!("${}.{:02}", out, c)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SEEDS: [f64; 4] = [25.0, 250.0, 2500.0, 25000.0];
    fn at(s: &Book, op: Op) -> Result<Book, String> { s.apply("01S1", &op) }
    fn put(s: &Book) -> Book { at(s, Op::Bill { amount: 2000 }).unwrap() }
    fn draw(s: &Book, bet: i64, win: i64) -> Result<Book, String> { at(s, Op::Spin { bet, win, stops: vec![3, 1, 7], meters: SEEDS }) }
    fn collect(s: &Book) -> Book { at(&at(s, Op::Print).unwrap(), Op::Take).unwrap() }
    fn reload(s: &Book) -> Book { Book::from_text(&s.to_text()).unwrap() }

    // The four cases of their test_tickets.js, in the same order.
    #[test]
    fn printing_reload_and_pickup_leave_cash_unchanged() {
        let s = reload(&at(&draw(&put(&Book::new(SEEDS)), 88, 32).unwrap(), Op::Print).unwrap());
        assert_eq!(s.printer.as_ref().unwrap().amount, 1944);
        assert_eq!(s.credit, 0);
        for op in [Op::Bill { amount: 2000 }, Op::Print, Op::Spin { bet: 88, win: 0, stops: vec![], meters: SEEDS }, Op::Insert { id: 1 }, Op::Kiosk { id: 1 }, Op::Cashier { id: 1 }] { assert!(at(&s, op).is_err()); }
        let w = at(&s, Op::Take).unwrap();
        assert_eq!((w.inserted, w.redeemed), (2000, 0)); // their check: cash is 198000 of 200000
        assert_eq!(w.tickets[0].amount, 1944);
        assert!(at(&w, Op::Take).is_err());
    }

    #[test]
    fn two_amounts_two_machines_redeem_once() {
        let mut s = collect(&put(&collect(&draw(&put(&Book::new(SEEDS)), 88, 0).unwrap())));
        assert_ne!(s.tickets[0].id, s.tickets[1].id);
        s = s.apply("21N1", &Op::Insert { id: 1 }).unwrap(); // a ticket's value is the book's, never the caller's
        assert_eq!(s.credit, 1912);
        assert!(at(&s, Op::Print).is_err()); // the credit is at 21N1
        s = s.apply("21N1", &Op::Print).unwrap().apply("21N1", &Op::Take).unwrap();
        s = at(&s, Op::Kiosk { id: 3 }).unwrap();
        s = at(&s, Op::Cashier { id: 2 }).unwrap();
        assert_eq!(s.inserted - s.redeemed, 88); // their check: cash is 199912
        for id in [1u32, 2, 3, 4, 0, u32::MAX] { for op in [Op::Kiosk { id }, Op::Insert { id }, Op::Cashier { id }] { assert!(at(&s, op).is_err()); } }
    }

    #[test]
    fn invalid_money_never_changes_the_input_record() {
        let s = put(&Book::new(SEEDS));
        for bad in [-1, 0, 2001, MAX, i64::MAX, i64::MIN] { assert!(draw(&s, bad, 0).is_err()); }
        for bad in [-1, MAX + 1, i64::MAX] { assert!(draw(&s, 1, bad).is_err()); }
        assert_eq!(s.credit, 2000);
        let mut cooked = s.clone(); cooked.inserted = 90;
        assert_eq!(cooked.verify(), Err("Balance check failed".into()));
        assert!(at(&draw(&s, 2000, 0).unwrap(), Op::Print).is_err());
        for bad in [0, 1, 1999, 2001, 5000, -2000] { assert_eq!(at(&Book::new(SEEDS), Op::Bill { amount: bad }), Err("Invalid bill".into())); }
    }

    #[test]
    fn a_jackpot_and_feature_total_survive_reload_in_integer_cents() {
        let s = collect(&draw(&put(&Book::new(SEEDS)), 100, 2_500_001).unwrap());
        assert_eq!(s.tickets[0].amount, 2_501_901);
        assert_eq!(at(&reload(&s), Op::Cashier { id: 1 }).unwrap().redeemed, 2_501_901);
    }

    // And what the file adds.
    #[test]
    fn the_file_round_trips_and_refuses_tampering() {
        let mut s = collect(&draw(&put(&Book::new(SEEDS)), 88, 1234).unwrap());
        s = put(&s);
        s.meters = [25.123456789012345, 250.5, 2500.25, 25000.125];
        s.verify().unwrap();
        let text = s.to_text();
        assert_eq!(Book::from_text(&text).unwrap(), s);
        assert!(Book::from_text(&text.replace("credit 2000", "credit 9000")).is_err());
        assert!(Book::from_text(&text[..text.len() - 30]).is_err());
        assert!(Book::from_text("").is_err());
        assert_eq!(dollars(2_501_901), "$25,019.01");
        assert_eq!(dollars(88), "$0.88");
    }

    #[test]
    fn one_machine_at_a_time_and_the_ticket_first() {
        let s = put(&Book::new(SEEDS));
        assert_eq!(s.apply("04N2", &Op::Bill { amount: 2000 }), Err("Cash out at the previous machine first".into()));
        let p = at(&s, Op::Print).unwrap();
        assert_eq!(at(&p, Op::Bill { amount: 2000 }), Err("Take your printed ticket first".into()));
        assert_eq!(p.apply("04N2", &Op::Take), Err("Cash out at the previous machine first".into()));
        let t = at(&p, Op::Take).unwrap();
        assert!(t.at.is_none());
        t.apply("04N2", &Op::Insert { id: 1 }).unwrap();
    }
}
