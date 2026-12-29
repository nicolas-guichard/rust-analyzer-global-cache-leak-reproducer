struct Comparable;
impl PartialEq<Comparable> for () {
    fn eq(&self, _: &Comparable) -> bool {
        true
    }
}

fn either_broke_because_of_mismatch() -> bool {
    () == Comparable
}

fn main() {
    dbg!(either_broke_because_of_mismatch());
}
