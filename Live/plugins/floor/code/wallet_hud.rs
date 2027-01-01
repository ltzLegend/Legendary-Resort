fn wallet_panel(b:Bar,w:&cashier::Window,f:&economy::Session,chips:u64){
  crate::display::teller(w,f.pocket(),chips,&b)
}