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

// 3. Same-arm winning path with `pending == None` while abandoned pending nodes remain
//    in the arena: `; first` commits the enclosing repetition, 600 `a`s generate abandoned
//    `$( @ $y:ident )?` nodes, and `; second` commits with `pending == None`.
macro_rules! winning_none_with_abandoned {
    ( $( $( a )* ; $x:ident )* $( @ $y:ident )? ) => {
        (
            &[ $( stringify!($x) ),* ][..],
            &[ $( stringify!($y) ),* ][..],
        )
    };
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

// 5. Failed capturing arm followed by a successful arm with a different capture-tree layout
//    (flat repetition + scalar vs. nested repetition).
macro_rules! fallback_arm {
    ( $( $a:ident ),+ ; $b:expr ) => { 0 };
    ( $( ( $( $x:ident ),+ ) );+ ) => {
        0 $( $( + stringify!($x).len() )+ )+
    };
}

// 6. Nullable `:vis` fragment inside an otherwise nonempty repetition.
macro_rules! nullable_vis {
    ( $( $v:vis fn $name:ident; )* ) => {
        &[ $( (stringify!($v), stringify!($name)) ),* ][..]
    };
}

// 7. Cross-token quadratic abandoned-node pattern (small N for fast CI) exercising compaction.
macro_rules! many_abandoned_pairs {
    ( $( a )* $( a )* $( @ $x:ident )? b ) => { 0 };
    ( $( $rest:tt )* ) => { 1 };
}

// 8. Single-token epsilon-expansion storm: 12 separated optional groups visit the final
//    capturing sequence 2^12 = 4096 times on a single token while `next_mps` stays empty.
macro_rules! single_token_epsilon_storm {
    (
        $( $( a )? ),* $( $( a )? ),* $( $( a )? ),* $( $( a )? ),*
        $( $( a )? ),* $( $( a )? ),* $( $( a )? ),* $( $( a )? ),*
        $( $( a )? ),* $( $( a )? ),* $( $( a )? ),* $( $( a )? ),*
        $( @ $x:ident )? b
    ) => { 0 };
    ( c ) => { 1 };
}

// 9. Mid-token compaction while `next_mps` already holds a live winning `pending` chain:
//    on token `a`, entering the first optional group pushes a live pending node and advances
//    into `next_mps`; skipping it enters the second optional group's 2^10 = 1024 epsilon storm
//    on the same token, forcing `compact_pending` to scan and rewrite the root in `next_mps`.
macro_rules! compact_with_live_next_mps {
    (
        $( a $( ! $x:ident )? ; $end:ident )?
        $(
            $( $( c )? ),* $( $( c )? ),* $( $( c )? ),* $( $( c )? ),* $( $( c )? ),*
            $( $( c )? ),* $( $( c )? ),* $( $( c )? ),* $( $( c )? ),* $( $( c )? ),*
            $( @ $y:ident )?
            b
        )?
    ) => {
        (
            &[ $( &[ $( stringify!($x) ),* ][..] ),* ][..],
            &[ $( stringify!($end) ),* ][..],
            &[ $( &[ $( stringify!($y) ),* ][..] ),* ][..],
        )
    };
}

// 10. Non-ambiguous ambiguity probe hitting a capturing sequence (`checking_for_ambiguity == true`),
//     plus multi-metavar & 3-level nested sequence (`seq_depth == 2`, `num_metavar_decls == 2`).
macro_rules! probe_and_deep_multi {
    (
        $( a $( [ $( $k:ident : $v:expr ),* ] )? )* ;
        $( $hit:ident )?
        $( @ $unused:ident )?
        !
    ) => {
        (
            vec![ $( vec![ $( vec![ $( (stringify!($k), $v) ),* ] ),* ] ),* ],
            &[ $( stringify!($hit) ),* ][..],
            &[ $( stringify!($unused) ),* ][..],
        )
    };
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

macro_rules! invoke_winning_none_600 {
    () => {
        invoke_winning_none_600!(@step (a a a a a a a a a a))
    };
    ( @step ( $( $t:tt )* ) ) => {
        invoke_winning_none_600!(@step2 (
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
        ))
    };
    ( @step2 ( $( $t:tt )* ) ) => {
        winning_none_with_abandoned!(
            ; first
            $( $t )* $( $t )* $( $t )* $( $t )* $( $t )* $( $t )*
            ; second
        )
    };
}

fn main() {
    // 1. Nested empty captures + live compaction.
    let (nested, end) = nested_empty_and_compact!(a a @ first a a @ second a ; done);
    assert_eq!(nested, &[&[][..], &["first"][..], &[][..], &["second"][..], &[][..]]);
    assert_eq!(end, "done");

    let (nested_big, end_big) = repeat_600_a!(nested_empty_and_compact ; a @ last ; fin);
    assert_eq!(nested_big.len(), 601);
    assert!(nested_big[..600].iter().all(|s| s.is_empty()));
    assert_eq!(nested_big[600], &["last"]);
    assert_eq!(end_big, "fin");

    // 2. Skipped sequences at EOF.
    let (sx, sy, sz): (&[&str], &[&str], &[i32]) = skipped_at_eof!();
    assert!(sx.is_empty() && sy.is_empty() && sz.is_empty());

    // 3. Same-arm winning `pending == None` with >512 abandoned nodes.
    let (wn_x, wn_y): (_, &[&str]) = invoke_winning_none_600!();
    assert_eq!(wn_x, &["first", "second"]);
    assert!(wn_y.is_empty());

    // 4. Interleaved abandoned + live chain across compaction.
    let (inter, iy, iend): (_, &[&str], _) =
        repeat_600_a!(interleaved_compaction ; a @ mid a ; ok);
    assert_eq!(inter.len(), 602);
    assert!(inter[..600].iter().all(|s| s.is_empty()));
    assert_eq!(inter[600], &["mid"]);
    assert!(inter[601].is_empty());
    assert!(iy.is_empty());
    assert_eq!(iend, "ok");

    // 5. Fallback arm with different capture-tree layout.
    assert_eq!(fallback_arm!((foo, bar); (baz)), "foobarbaz".len());

    // 6. Nullable `:vis`.
    let vis = nullable_vis!(fn a; pub fn b; pub(crate) fn c;);
    assert_eq!(vis, &[("", "a"), ("pub", "b"), ("pub(crate)", "c")]);

    // 7. Cross-token quadratic abandoned pairs.
    assert_eq!(
        many_abandoned_pairs!(
            a a a a a a a a a a a a a a a a a a a a
            a a a a a a a a a a a a a a a a a a a a c
        ),
        1,
    );

    // 8. Single-token epsilon-expansion storm.
    assert_eq!(single_token_epsilon_storm!(c), 1);

    // 9. Mid-token compaction while `next_mps` holds a live winning `pending` chain.
    let (ln_x, ln_end, ln_y): (_, _, &[&[&str]]) = compact_with_live_next_mps!(a ! live ; ok);
    assert_eq!(ln_x, &[&["live"][..]]);
    assert_eq!(ln_end, &["ok"]);
    assert!(ln_y.is_empty());

    // 10. Ambiguity probe hitting a capturing sequence + 3-level nested multi-metavar across compaction.
    let (dm, dm_hit, dm_unused): (_, _, &[&str]) =
        repeat_600_a!(probe_and_deep_multi ; a [k1: 10, k2: 20] ; win !);
    assert_eq!(dm.len(), 601);
    assert!(dm[..600].iter().all(|s| s.is_empty()));
    assert_eq!(dm[600], vec![vec![("k1", 10), ("k2", 20)]]);
    assert_eq!(dm_hit, &["win"]);
    assert!(dm_unused.is_empty());
}
