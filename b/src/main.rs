struct Convertible;
impl From<Convertible> for () {
    fn from(_: Convertible) -> Self {
        ()
    }
}

fn or_broke_by_being_ambiguous() -> bool {
    () == Convertible.into()
}

fn main() {
    dbg!(or_broke_by_being_ambiguous());
}
