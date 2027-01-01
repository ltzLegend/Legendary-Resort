#[repr(C)]
#[derive(Default,Clone,Copy,Debug,PartialEq,Eq)]
struct Id(u64,u64);
impl Id {
    fn valid(self)->bool{self!=NONE}
    fn args(self)->[u64;2]{[self.0,self.1]}
}
const NONE:Id=Id(0,0);
