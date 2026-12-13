// scam: Rust token trees are both the input and the output of rewrite rules.
#[doc(hidden)]
#[macro_export]
macro_rules! __scam_t {
    ((& $l:lifetime $t:tt)) => { &$l $crate::__scam_t!($t) };
    ((& $t:tt)) => { &$crate::__scam_t!($t) };
    ((&mut $t:tt)) => { &mut $crate::__scam_t!($t) };
    ((impl $b:path)) => { impl $b };
    ((:: $t:ty)) => { $t };
    ((tup $($a:tt)*)) => { ($($crate::__scam_t!($a)),*) };
    (($n:ident $($a:tt)+)) => { $n<$($crate::__scam_t!($a)),+> };
    ([$t:tt $($n:tt)?]) => { [$crate::__scam_t!($t) $(; $n)?] };
    ($t:ty) => { $t };
}
#[doc(hidden)]
#[macro_export]
macro_rules! __scam_p {
    ((mut $n:ident)) => { mut $n };
    (($n:ident $($a:tt)*)) => { $n($($crate::__scam_p!($a)),*) };
    ([$($a:tt)*]) => { ($($crate::__scam_p!($a)),*) };
    ($a:pat) => { $a };
}
#[doc(hidden)]
#[macro_export]
macro_rules! __scam_e {
    ((@ rewrite $state:tt)) => { rewrite_step! { $state } };
    // Dereference must expand to a place, not a value in a block: (set (* p) x).
    ((* $x:tt)) => { (*$crate::__scam_e!($x)) };
    ((& $x:tt)) => { (&$crate::__scam_e!($x)) };
    ((! $x:tt)) => { (!$crate::__scam_e!($x)) };
    ((- $x:tt)) => { (-$crate::__scam_e!($x)) };
    (@binary $op:tt $x:tt $y:tt; $($b:tt)*) => {{
        macro_rules! binary {
            $(($b) => { ($crate::__scam_e!($x) $b $crate::__scam_e!($y)) };)*
        }
        binary!($op)
    }};
    ((static true $a:tt $b:tt)) => { $crate::__scam_e!($a) };
    ((static false $a:tt $b:tt)) => { $crate::__scam_e!($b) };
    ((do $($s:tt)+)) => { { $($crate::__scam_e!($s));+ } };
    ((let mut $n:ident $v:tt)) => { let mut $n = $crate::__scam_e!($v); };
    ((let $p:tt $v:tt)) => { let $crate::__scam_p!($p) = $crate::__scam_e!($v); };
    ((set $n:tt $v:tt)) => { $crate::__scam_e!($n) = $crate::__scam_e!($v) };
    ((if $c:tt $a:tt $b:tt)) => { if $crate::__scam_e!($c) { $crate::__scam_e!($a) } else { $crate::__scam_e!($b) } };
    ((while $c:tt $($b:tt)+)) => { while $crate::__scam_e!($c) { $($crate::__scam_e!($b);)+ } };
    ((for $p:tt $i:tt $($b:tt)+)) => { for $crate::__scam_p!($p) in $crate::__scam_e!($i) { $($crate::__scam_e!($b);)+ } };
    ((match $v:tt $(($p:tt $b:tt $(when $g:tt)?))+)) => { match $crate::__scam_e!($v) { $($crate::__scam_p!($p) $(if $crate::__scam_e!($g))? => $crate::__scam_e!($b)),+ } };
    ((lam $($m:ident)? ($($a:ident)*) $($b:tt)+)) => { $($m)? |$($a),*| { $($crate::__scam_e!($b));+ } };
    ((&mut $a:tt)) => { (&mut $crate::__scam_e!($a)) };
    ((. $o:tt $m:ident $($a:tt)*)) => { $crate::__scam_e!($o).$m($($crate::__scam_e!($a)),*) };
    ((get $o:tt $f:tt)) => { $crate::__scam_e!($o).$f };
    ((range $a:tt $b:tt)) => { ($crate::__scam_e!($a)..$crate::__scam_e!($b)) };
    ((arr $($a:tt)*)) => { [$($crate::__scam_e!($a)),*] };
    ((tup $($a:tt)*)) => { ($($crate::__scam_e!($a)),*) };
    ((vec $($a:tt)*)) => { vec![$($crate::__scam_e!($a)),*] };
    ((new $n:ident $(($f:ident $v:tt))*)) => { $n { $($f: $crate::__scam_e!($v)),* } };
    ((try $a:tt)) => { $crate::__scam_e!($a)? };
    ((ret $a:tt)) => { return $crate::__scam_e!($a) };
    ((as $v:tt $($t:tt)+)) => { ($crate::__scam_e!($v) $(as $crate::__scam_t!($t))+) };
    ((rep $v:tt $n:tt)) => { [$crate::__scam_e!($v); $crate::__scam_e!($n)] };
    ((unsafe $a:tt)) => { unsafe { $crate::__scam_e!($a) } };
    ((typed $n:ident $t:tt $v:tt)) => { let $n: $crate::__scam_t!($t) = $crate::__scam_e!($v); };
    ((loop $($b:tt)+)) => { loop { $($crate::__scam_e!($b);)+ } };
    ((break)) => { break };
    ((continue)) => { continue };
    ((include-text $file:literal)) => { include_str!($file) };
    ((cfg? $m:meta)) => { cfg!($m) };
    ((check $a:tt)) => { assert!($crate::__scam_e!($a)) };
    ((same $a:tt $b:tt)) => { assert_eq!($crate::__scam_e!($a), $crate::__scam_e!($b)) };
    ((fmt $f:literal $($a:tt)*)) => { format!($f $(, $crate::__scam_e!($a))*) };
    ((print $f:literal $($a:tt)*)) => { println!($f $(, $crate::__scam_e!($a))*) };
    ((:: $p:path)) => { $p };
    ((call $p:path $(, $a:tt)*)) => { $p($($crate::__scam_e!($a)),*) };
    (($f:ident $($a:tt)*)) => { $f($($crate::__scam_e!($a)),*) };
    (($op:tt $x:tt $y:tt)) => {
        $crate::__scam_e!(@binary $op $x $y; + - * / % & | ^ << >> && || == != < <= > >=)
    };
    (()) => { () };
    ($a:ident) => { $a };
    ($a:literal) => { $a };
}

/// Define Rust items using static Lisp forms and optional rewrite rules.
#[macro_export]
macro_rules! scam {
    ($(($($item:tt)*))*) => { $($crate::scam! { @ $($item)* })* };
    (@ use $p:path) => { use $p; };
    (@ ffi $(($n:ident ($(($a:ident $t:tt))*) $o:tt))+) => {
        unsafe extern "C" {
            $(fn $n($($a: $crate::__scam_t!($t)),*) -> $crate::__scam_t!($o);)+
        }
    };
    (@ variadic $n:ident ($(($a:ident $t:tt))+) $o:tt) => {
        unsafe extern "C" {
            fn $n($($a: $crate::__scam_t!($t),)+ ...) -> $crate::__scam_t!($o);
        }
    };
    (@ drop-for $t:tt $this:ident $($b:tt)+) => {
        impl Drop for $crate::__scam_t!($t) {
            fn drop(&mut $this) { $($crate::__scam_e!($b);)+ }
        }
    };
    (@ test $n:ident $($b:tt)+) => {
        #[test]
        fn $n() { $($crate::__scam_e!($b);)+ }
    };
    (@ rewrite $state:tt) => { rewrite_step! { $state } };
    (@ rules $( $lhs:tt => $rhs:tt );+ $(;)?) => {
        macro_rules! rewrite_step {
            ((@ expr $out:tt)) => { $crate::__scam_e! { $out } };
            ((@ item $out:tt)) => { $crate::scam! { $out } };
            $( ($lhs) => { rewrite_step! { $rhs } }; )+
        }
    };
    (@ struct $(#[$m:meta])* $n:ident $([$($p:ident)*])? $(($f:ident $t:tt))*) => {
        $(#[$m])*
        pub struct $n $(<$($p),*>)? { $(pub $f: $crate::__scam_t!($t)),* }
    };
    // Generics are structured: lifetimes, then plain type names, then (Name Bound) with one path bound.
    (@ fn $v:vis $n:ident $(extern $abi:literal)? $([$($l:lifetime)* $($p:ident)* $(($g:ident $gb:path))*])? ($(($a:ident $t:tt))*) $o:tt $($b:tt)+) => {
        $v $(extern $abi)? fn $n $(<$($l,)* $($p,)* $($g: $gb,)*>)? ($($a: $crate::__scam_t!($t)),*) -> $crate::__scam_t!($o) { $($crate::__scam_e!($b));+ }
    };
    (@ type $n:ident $($t:tt)?) => { type $n $(= $crate::__scam_t!($t))?; };
    (@ const $n:ident $t:tt $v:tt) => { const $n: $crate::__scam_t!($t) = $crate::__scam_e!($v); };
}
