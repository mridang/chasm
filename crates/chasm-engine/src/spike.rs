//! Spike surface for breaking-change detection. Not a real API.

/// Returns the value one.
#[must_use]
pub fn ping() -> u32 {
    1
}

/// Returns two.
#[deprecated(note = "use ping")]
#[doc(hidden)]
pub fn pong() -> u32 {
    2
}

fn inner() -> u32 {
    3
}

/// Crate-only helper.
fn crate_only() -> u32 {
    4
}

/// A closed shape.
pub trait Shape {
    /// Area of the shape.
    fn area(&self) -> f64;

    /// Number of sides.
    const SIDES: u32 = 4;

    /// Display name.
    const NAME: &'static str;


    /// Distance around the shape.
    fn perimeter(&self) -> f64;

    /// Scaled area.
    fn scaled<F: Fn(f64) -> f64>(&self, f: F) -> f64
    where
        Self: Sized,
    {
        f(self.area())
    }

    /// Ticked area.
    fn tick<F: Fn(f64) -> f64>(&self, f: F) -> f64 {
        f(self.area())
    }
}

/// A square.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Square {
    pub side: f64,
}

impl Shape for Square {
    const NAME: &'static str = "square";
    fn perimeter(&self) -> f64 {
        4.0 * self.side
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

/// Describes a value.
pub trait Describe {
    /// Text form.
    fn describe(&self) -> String {
        String::new()
    }
}

impl<T: std::fmt::Debug> Describe for T {}

/// A tag.
#[derive(Debug, PartialEq, Eq)]
pub struct Tag {
    pub id: u32,
}


/// A handle.
pub struct Handle {
    id: u32,
    link: std::rc::Rc<u8>,
}

impl Handle {
    /// Creates a handle.
    pub fn new() -> Self {
        Handle { id: 0, link: std::rc::Rc::new(0) }
    }
}

/// Meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meters(pub f64, pub f64);

/// Marker.
#[derive(Debug)]
pub struct Marker {}

/// Config.
#[derive(Debug)]
#[non_exhaustive]
pub struct Config {
    pub name: String,
}

/// Phase.
#[derive(Debug)]
#[non_exhaustive]
pub enum Phase {
    Start,
    Middle,
    End,
}

/// A figure.
#[derive(Debug)]
pub enum Figure {
    Dot,
    Circle {
        r: f64,
    },
}

/// A level.
#[repr(u8)]
#[derive(Debug)]
pub enum Level2 {
    High = 2,
    Low = 1,
}

/// An order.
#[repr(u8)]
#[derive(Debug)]
pub enum Order {
    Second,
    First,
}

/// A pack.
pub struct Pack<const N: usize = 4> {
    data: [u8; N],
}

impl<const N: usize> Pack<N> {
    /// Creates a pack.
    pub fn new() -> Self {
        Pack { data: [0; N] }
    }

    /// Length of the pack.
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

/// A wrapper.
pub struct Wrap<T, U> {
    value: T,
    tag: std::marker::PhantomData<U>,
}

impl<T, U> Wrap<T, U> {
    /// Creates a wrapper.
    pub fn new(value: T) -> Self {
        Wrap { value, tag: std::marker::PhantomData }
    }

    /// The wrapped value.
    pub fn get(&self) -> &T {
        &self.value
    }
}

/// A second wrapper.
pub struct Wrap2<T, U = ()> {
    value: T,
    tag: std::marker::PhantomData<U>,
}

impl<T> Wrap2<T> {
    /// Creates a second wrapper.
    pub fn new(value: T) -> Self {
        Wrap2 { value, tag: std::marker::PhantomData }
    }

    /// The wrapped value.
    pub fn get(&self) -> &T {
        &self.value
    }
}

/// A note.
#[derive(Debug)]
pub struct Note<'a> {
    pub body: &'a str,
}

/// Sums values.
pub fn total<I: IntoIterator<Item = u32>>(items: I) -> u32 {
    items.into_iter().sum()
}

/// Numbers.
pub fn nums() -> std::ops::Range<u64> {
    1u64..3
}

/// Duplicates a value.
pub fn dup<X>(t: X) -> (X, X)
where
    X: Clone + Copy,
{
    (t.clone(), t)
}

/// A limit.
pub static mut LIMIT: u32 = 3;

/// A cap.
pub const CAP: u32 = 4;

/// The answer.
pub unsafe fn answer() -> u32 {
    42
}

/// Fetches a number.
pub async fn fetch() -> u32 {
    7
}

/// A counter.
pub struct Counter {
    n: u64,
}

impl Counter {
    /// Creates a counter.
    pub fn new() -> Self {
        Counter { n: 0 }
    }

    /// The count.
    pub fn get(self) -> u32 {
        self.n as u32
    }
}

/// First even value.
pub fn first_even(v: &[u32]) -> u32 {
    v.iter().copied().find(|x| x % 2 == 0).unwrap_or(0)
}

/// A label.
pub trait Label {
    /// The label text.
    fn label(&self) -> String;
}

/// A point.
pub struct Pt;

impl Label for Pt {
    fn label(&self) -> String {
        String::from("pt")
    }
}

/// Boxed label.
pub fn boxed_label() -> &'static dyn Label {
    &Pt
}

/// Parse failure.
#[derive(Debug)]
pub enum ParseFail {
    Empty,
    Bad,
}

/// Parses a number.
pub fn parse_num(s: &str) -> Result<u32, String> {
    if s.is_empty() {
        return Err(String::new());
    }
    s.parse().map_err(|_| String::new())
}

/// Doubles an expression.
macro_rules! spike_twice {
    ($e:expr) => {
        $e * 2
    };
}

/// Extra value.
#[cfg(feature = "spike-extra")]
pub fn extra() -> u32 {
    5
}

/// A gauge.
#[derive(Debug)]
pub(crate) struct Gauge {
    pub v: u32,
}

/// Converts to a value.
pub trait Convert<T = u32> {
    /// Converts the value.
    fn conv(&self) -> T;
}

/// A token.
pub unsafe trait Token {}

pub use self::Square as Sq;
