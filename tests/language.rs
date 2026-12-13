use scam::scam;

scam! {
    (rules
        (pick left $x:tt $y:tt) => (@ expr $x);
        (pick right $x:tt $y:tt) => (@ expr $y);
        (twice $x:tt $caller:tt) => (@ expr (do (let tmp $x) (+ (+ tmp tmp) $caller))))
    (fn choose ((tmp i32)) i32
        (@ rewrite (twice (@ rewrite (pick right missing 10)) tmp)))
    (test syntax_and_scope (same (choose 22) 42))
}
