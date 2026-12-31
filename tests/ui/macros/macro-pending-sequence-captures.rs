//@ run-pass
// Regression tests for shared capture storage and pending sequence compaction in `TtParser`.

// 1. Nested repetitions with empty inner captures in alternating outer iterations,
//    plus crossing the `compact_pending` threshold (512) with live nested chains.
macro_rules! nested_empty_and_compact {
    (
        $( a $( @ $x:ident )? )* ;
        $end:ident
    ) => {
        (
            &[ $( &[ $( stringify!($x) ),* ][..] ),* ][..],
            stringify!($end),
        )
    };
}

// 2. Multiple consecutive skipped capturing sequences accepted at EOF.
macro_rules! skipped_at_eof {
    ( $( a $x:ident )? $( b $y:ident )* $( c $z:expr )? ) => {
        (
            &[ $( stringify!($x) ),* ][..],
            &[ $( stringify!($y) ),* ][..],
            &[ $( $z ),* ][..],
        )
    };
}

// 3. Winning path has no pending link while >512 abandoned nodes are recorded.
macro_rules! abandoned_nodes_winning_none {
    ( $( a )* $( @ $x:ident )? b ) => { "wrong" };
    ( $( a )* c ) => { "ok" };
}

// 4. Interleaved abandoned nodes with a live winning chain across compaction.
macro_rules! interleaved_compaction {
    ( $( a $( @ $x:ident )? )* $( ! $y:ident )? ; $end:ident ) => {
        (
            &[ $( &[ $( stringify!($x) ),* ][..] ),* ][..],
            &[ $( stringify!($y) ),* ][..],
            stringify!($end),
        )
    };
}

// 5. Failed capturing arm followed by a successful arm with a different capture layout.
macro_rules! fallback_arm {
    ( $( $a:ident ),+ ; $b:expr ) => { 0 };
    ( $( $x:ident ),+ : $y:ident ) => { stringify!($($x)+ $y).len() };
}

// 6. Nullable `:vis` fragment inside an otherwise nonempty repetition.
macro_rules! nullable_vis {
    ( $( $v:vis fn $name:ident; )* ) => {
        &[ $( (stringify!($v), stringify!($name)) ),* ][..]
    };
}

// 7. Quadratic abandoned-node pattern (small N for fast CI) exercising compaction.
macro_rules! many_abandoned_pairs {
    ( $( a )* $( a )* $( @ $x:ident )? b ) => { 0 };
    ( $( $rest:tt )* ) => { 1 };
}

macro_rules! repeat_600_a {
    ( $mac:ident ; $( $tail:tt )* ) => {
        repeat_600_a!(@step $mac ; (a a a a a a a a a a) ; $( $tail )* )
    };
    ( @step $mac:ident ; ( $( $t:tt )* ) ; $( $tail:tt )* ) => {
        repeat_600_a!(@step2 $mac ; (
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
        ) ; $( $tail )* )
    };
    ( @step2 $mac:ident ; ( $( $t:tt )* ) ; $( $tail:tt )* ) => {
        $mac!(
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
            $( $tail )*
        )
    };
}

fn main() {
    let (nested, end) = nested_empty_and_compact!(a a @ first a a @ second a ; done);
    assert_eq!(nested, &[&[][..], &["first"][..], &[][..], &["second"][..], &[][..]]);
    assert_eq!(end, "done");

    let (nested_big, end_big) = repeat_600_a!(nested_empty_and_compact ; a @ last ; fin);
    assert_eq!(nested_big.len(), 601);
    assert!(nested_big[..600].iter().all(|s| s.is_empty()));
    assert_eq!(nested_big[600], &["last"]);
    assert_eq!(end_big, "fin");

    let (sx, sy, sz): (&[&str], &[&str], &[i32]) = skipped_at_eof!();
    assert!(sx.is_empty() && sy.is_empty() && sz.is_empty());

    assert_eq!(repeat_600_a!(abandoned_nodes_winning_none ; c), "ok");

    let (inter, iy, iend): (_, &[&str], _) =
        repeat_600_a!(interleaved_compaction ; a @ mid a ; ok);
    assert_eq!(inter.len(), 602);
    assert!(inter[..600].iter().all(|s| s.is_empty()));
    assert_eq!(inter[600], &["mid"]);
    assert!(inter[601].is_empty());
    assert!(iy.is_empty());
    assert_eq!(iend, "ok");

    assert_eq!(fallback_arm!(foo, bar : baz), "foo bar baz".len());

    let vis = nullable_vis!(fn a; pub fn b; pub(crate) fn c;);
    assert_eq!(vis, &[("", "a"), ("pub", "b"), ("pub(crate)", "c")]);

    assert_eq!(
        many_abandoned_pairs!(
            a a a a a a a a a a a a a a a a a a a a
            a a a a a a a a a a a a a a a a a a a a c
        ),
        1,
    );
}
