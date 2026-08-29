# Rust Guide — Syntax, Basic Logic, Loops, and Pointers

A practical, no-fluff introduction to the Rust programming language, built around
runable examples with real data. Written because NimbleDB is a Rust project — the
same concepts power its storage engine.

---

## 1. What is Rust?

Rust is a **systems programming language**. That means it gives you low-level
control (memory, pointers, speed) like C/C++, but with modern safety guarantees
that prevent whole classes of bugs at compile time.

Three ideas make Rust special:

| Idea | What it means |
|------|---------------|
| **Ownership** | Every value has exactly one owner. When the owner goes away, the value is freed. No garbage collector. |
| **Borrowing** | You can *borrow* a value without owning it — read only (`&`) or read+write (`&mut`). Rust tracks this and forbids unsafe aliasing. |
| **Zero-cost abstractions** | High-level features (iterators, generics) compile down to code as fast as hand-written low-level code. |

Everything is typed. The compiler catches most mistakes *before* the program runs.

---

## 2. First program

```rust
fn main() {
    println!("Hello, NimbleDB!");
}
```

- `fn main()` — the entry point of every program.
- `println!("...")` — prints a line. `!` means it's a **macro**, not a function.

Compile and run:

```bash
rustc hello.rs        # produces ./hello
./hello

# or with Cargo (the standard way):
cargo new myapp
cd myapp
cargo run
```

---

## 3. Variables and types

Variables are **immutable by default**. Use `mut` to make them changeable.

```rust
fn main() {
    let x = 10;         // immutable — cannot change
    let mut y = 5;      // mutable — can change
    y = y + 1;

    let name: &str = "alice";     // explicitly typed
    let count: u32 = 42;          // unsigned 32-bit integer
    let temperature: f64 = 36.6;  // 64-bit float

    println!("x = {x}, y = {y}, name = {name}");
}
```

### Common types

| Type | Example | Notes |
|------|---------|-------|
| `i8..i128` | `-5i64` | signed integers |
| `u8..u128` | `255u8` | unsigned integers |
| `f32`, `f64` | `3.14f64` | floats |
| `bool` | `true` | `true` / `false` |
| `char` | `'A'` | single Unicode character |
| `&str` | `"hello"` | string slice (borrowed text) |
| `String` | `String::from("hi")` | owned, growable text |
| `(i32, bool)` | `(1, true)` | tuple — fixed-size group |
| `[i32; 3]` | `[1, 2, 3]` | fixed-size array |
| `Vec<i32>` | `vec![1, 2, 3]` | growable array (heap) |

### Shadowing

You can reuse a name with a new value or type:

```rust
let score = 100;
let score = score * 2;   // shadows the old score, now 200
let score = format!("final: {score}");  // even change the type (now String)
```

---

## 4. Arithmetic — add, subtract, multiply, divide

```rust
fn main() {
    let a = 10;
    let b = 3;

    println!("{}", a + b);   // addition      → 13
    println!("{}", a - b);   // subtraction   → 7
    println!("{}", a * b);   // multiplication→ 30
    println!("{}", a / b);   // division      → 3   (integers truncate!)
    println!("{}", a % b);   // remainder     → 1
}
```

**Watch out:** integer division truncates. `10 / 3` is `3`, not `3.33`. If you want
a decimal result, use floats:

```rust
let x = 10.0;
let y = 3.0;
println!("{}", x / y);   // 3.3333333333333335
```

You can mix the two explicitly:

```rust
let whole = 10;
let ratio = whole as f64 / 3.0;   // `as` converts; 3.333...
```

### Compound assignment

```rust
let mut total = 0;
total += 5;   // total = total + 5
total -= 2;   // total = total - 2
total *= 2;   // total = total * 2
total /= 4;   // total = total / 4
total %= 3;   // total = total % 3
```

### Overflow in debug builds

Rust panics on integer overflow when compiled in debug mode (the default for
`cargo run`). Use **saturating** or **wrapping** arithmetic when you need to be safe:

```rust
let max = u8::MAX;            // 255
println!("{}", max.saturating_add(1)); // 255 — stops at the limit
println!("{}", (255u8).wrapping_add(1)); // 0 — wraps around
```

---

## 5. Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b          // last expression is the return value (no `return`, no `;`)
}

fn main() {
    let sum = add(2, 3);
    println!("{sum}");    // 5
}
```

Rules:
- Parameters need types: `x: i32`.
- The return type comes after `->`.
- The *last expression* (no semicolon) is returned. `return` also works but is less idiomatic.
- `()` is the "unit" type — returned when a function has no meaningful value (like `void`).

---

## 6. Control flow — `if`, `match`

### `if`

```rust
let age = 17;
if age >= 18 {
    println!("adult");
} else if age >= 13 {
    println!("teen");
} else {
    println!("child");
}

// `if` can also produce a value:
let rating = if age >= 18 { "A" } else { "B" };
```

### `match` (the most powerful Rust construct)

```rust
enum Coin {
    Penny,
    Nickel(u32),      // variants can carry data
}

fn describe(coin: Coin) -> &'static str {
    match coin {
        Coin::Penny => "1 cent",
        Coin::Nickel(n) => {
            // arms can have blocks
            println!("worth {n} cents");
            "a nickel"
        }
    }
}
```

`match` is exhaustive: the compiler forces you to handle every case. It can run on
any value, not just enums:

```rust
let grade = 85;
let letter = match grade {
    90..=100 => "A",
    80..=89  => "B",
    70..=79  => "C",
    _        => "F",   // `_` catches everything else
};
```

---

## 7. Loops — `loop`, `while`, `for`

### `loop` — infinite until you break

```rust
let mut n = 0;
loop {
    n += 1;
    if n == 5 {
        break;              // stop the loop
    }
}
```

You can `break` with a *value*:

```rust
let mut n = 0;
let result = loop {
    n += 1;
    if n == 10 {
        break n * 100;      // loop evaluates to 1000
    }
};
println!("{result}");
```

### `while` — condition-checked

```rust
let mut fuel = 100;
while fuel > 0 {
    fuel -= 20;
    println!("burning fuel, left {fuel}");
}
```

### `for` — iterate over a collection

```rust
// over a range
for i in 1..=5 {
    println!("{i}");   // 1 2 3 4 5
}

// over a Vec
let scores = vec![90, 80, 70];
for s in &scores {          // `&` borrows — no copying
    println!("score: {s}");
}

// with index
for (i, s) in scores.iter().enumerate() {
    println!("scores[{i}] = {s}");
}
```

### Data example: sum of numbers

```rust
let numbers = vec![4, 8, 15, 16, 23, 42];
let mut sum = 0;
for n in &numbers {
    sum += n;
}
// or, the idiomatic one-liner:
let sum: i32 = numbers.iter().sum();
println!("sum = {sum}");   // 108
```

### `continue` skips an iteration

```rust
for i in 0..10 {
    if i % 2 == 0 {
        continue;          // skip even numbers
    }
    print!("{i} ");        // 1 3 5 7 9
}
```

---

## 8. Pointers: ownership, references, Box

### "Pointers" in safe Rust

Rust rarely exposes raw `*const T` pointers (that's `unsafe` territory). In safe
code you work with:

| Concept | Syntax | Meaning |
|---------|--------|---------|
| **Reference** (shared) | `&T` | a non-owning pointer that reads `T` |
| **Reference** (mutable) | `&mut T` | a non-owning pointer that reads *and writes* `T` |
| **Box** | `Box<T>` | an owning pointer to heap-allocated data |
| **Raw pointer** | `*const T` / `*mut T` | unsafe C-style pointer, only in `unsafe` |

Rust's rules: **one owner**, and you may have *either* many readers *or* one writer
for a value being borrowed — never both at once while writing.

### References (`&`) with data

```rust
fn main() {
    let city = String::from("Hyderabad");

    // borrow it (read) — does NOT take ownership
    let len = measure(&city);
    println!("{city} has {len} chars");   // city is still usable

    // pass by reference into a function
    fn measure(s: &String) -> usize {
        s.len()
    }
}
```

### Mutable references (`&mut`) with data

```rust
fn bump(value: &mut i32) {
    *value += 1;   // `*` follows the reference to write through it
}

fn main() {
    let mut counter = 0;
    for _ in 0..5 {
        bump(&mut counter);
    }
    println!("{counter}");   // 5
}
```

### The borrow checker in action

```rust
// ❌ ERROR: cannot borrow `data` twice
let data = String::from("abc");
let a = &data;         // shared borrow
let b = &data;         // shared borrow — fine, many readers OK
// let c = &mut data;  // ❌ ERROR: can't write while readers exist

// ✅
let mut data = String::from("abc");
{
    let r = &mut data;   // one writer
    r.push('!');
}                        // writer's borrow ends here
println!("{data}");      // "abc!" — safe to read again
```

### `Box<T>` — heap pointer that owns

A `Box` is a pointer to data on the heap. It owns its data; when it drops, the
heap memory is freed automatically.

```rust
let boxed: Box<i32> = Box::new(42);   // 42 lives on the heap
println!("{}", *boxed);                // follow the pointer → 42

let boxed_list: Box<Vec<i32>> = Box::new(vec![1, 2, 3]);
for n in boxed_list.iter() {           // auto-deref: no need for *
    print!("{n} ");
}
```

A classic `Box` use: making recursive types. A `Node` can't store itself by value
(that would be infinitely sized), so it stores a `Box`:

```rust
struct Node {
    value: i32,
    next: Option<Box<Node>>,   // heap-allocated child, `None` = end of list
}

fn main() {
    let list = Node {
        value: 1,
        next: Some(Box::new(Node { value: 2, next: None })),
    };
    println!("{} -> {}", list.value, list.next.unwrap().value);
}
```

### The `->` mental model

| If you need… | Use |
|--------------|-----|
| to read a value without moving it | `&T` |
| to modify a value you were given | `&mut T` |
| to own heap data with a fixed pointer | `Box<T>` |
| a nullable / optional value | `Option<T>` |
| a pointer that can be null (FFI only) | `*const T` in `unsafe` |

---

## 9. Two helpers you'll see everywhere: `Option` and `Result`

### `Option<T>` — "this might be missing"

```rust
fn find(index: usize, data: &[i32]) -> Option<i32> {
    if index < data.len() {
        Some(data[index])
    } else {
        None
    }
}

fn main() {
    let data = [10, 20, 30];
    match find(1, &data) {
        Some(v) => println!("found {v}"),
        None    => println!("missing"),
    }

    // quick unwraps:
    let v = find(0, &data).unwrap_or(-1);   // 10, or -1 if None
}
```

### `Result<T, E>` — "this might fail"

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("cannot divide by zero".into())
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10.0, 2.0) {
        Ok(r) => println!("result: {r}"),
        Err(e) => println!("error: {e}"),
    }
}
```

The `?` operator bubbles errors up automatically — you'll see it all over NimbleDB:

```rust
fn read_page_safely() -> Result<i32, std::io::Error> {
    let text = std::fs::read_to_string("data.txt")?;  // returns early on error
    Ok(text.len() as i32)
}
```

---

## 10. Aggregate example: a tiny exercise combining everything

A small program that stores a list of people, filters by age, computes the average
age of adults, and sums their weights — using ownership, references, loops,
arithmetic, and `Option`/`Result`-style thinking.

```rust
struct Person {
    name: String,
    age: i32,
    weight_kg: f64,
}

fn main() {
    let people = vec![
        Person { name: "Alice".into(),   age: 17, weight_kg: 55.0 },
        Person { name: "Bob".into(),     age: 34, weight_kg: 80.0 },
        Person { name: "Carol".into(),   age: 29, weight_kg: 62.5 },
    ];

    let mut adult_count = 0;
    let mut age_sum = 0;
    let mut weight_sum = 0.0;

    for p in &people {                 // borrow each person — no copies
        if p.age >= 18 {
            adult_count += 1;          // += arithmetic
            age_sum += p.age;
            weight_sum += p.weight_kg;
            println!("adult: {} ({} yrs)", p.name, p.age);
        }
    }

    if adult_count > 0 {
        let avg_age = age_sum / adult_count;              // integer division
        let avg_weight = weight_sum / adult_count as f64; // float division
        println!("adults: {adult_count}");
        println!("avg age:     {avg_age}");
        println!("avg weight:  {avg_weight}");
    } else {
        println!("no adults found");
    }
}
```

```
adult: Bob (34 yrs)
adult: Carol (29 yrs)
adults: 2
avg age:     31
avg weight:  71.25
```

---

## 11. Object-Oriented Programming (OOP) in Rust

Rust is not a classic OOP language — there is **no class inheritance**. Instead it
gives you the same three pillars through different tools:

| OOP pillar | Rust equivalent |
|------------|-----------------|
| Encapsulation | `struct` with `pub`/private fields |
| Methods | `impl` blocks |
| Polymorphism / interfaces | `trait` + trait objects (`&dyn Trait`) |
| Inheritance (shared behavior) | composition + traits (deliberately *not* supported) |

### 11.1 Structs — data with fields

```rust
struct Account {
    owner: String,
    balance: i64,
    // `pub` makes it visible outside the module; without `pub` it's private
    pin: u32,
}
```

### 11.2 Methods and constructors — `impl` blocks

Methods are functions that take `self`, `&self`, or `&mut self`. The first
parameter decides visibility:

| Receiver | Effect |
|----------|--------|
| `self` | consumes the object (takes ownership) |
| `&self` | reads without changing |
| `&mut self` | reads and modifies |

```rust
impl Account {
    // associated function — no self → acts like a constructor (Account::new(...))
    fn new(owner: &str, pin: u32) -> Account {
        Account {
            owner: owner.to_string(),
            balance: 0,
            pin,
        }
    }

    fn balance(&self) -> i64 {          // read-only method
        self.balance
    }

    fn deposit(&mut self, amount: i64) {  // mutating method
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: i64) -> Result<i64, String> {
        if amount > self.balance {
            Err("insufficient funds".into())
        } else {
            self.balance -= amount;
            Ok(self.balance)
        }
    }
}
```

Notice `&mut self` is just a mutable reference — the exact same borrow-checking
rules from section 8 apply: you can't call `deposit` on a value you only hold as
`&`.

### 11.3 Encapsulation with data

```rust
fn main() {
    let mut acc = Account::new("Alice", 1234);
    acc.deposit(10_000);
    acc.deposit(5_000);
    let new_balance = acc.withdraw(3_000).unwrap();
    println!("{} balance: {} -> {}", acc.owner, acc.balance(), new_balance);
    // acc.pin is PRIVATE — `println!("{}", acc.pin)` does not compile outside the module
}
```

### 11.4 Traits — interfaces + polymorphism

A `trait` declares behavior. Any type can implement it, so unrelated types can be
used interchangeably.

```rust
trait Describable {
    fn describe(&self) -> String;                    // required (no body)
    fn label(&self) -> String {                      // default implementation
        format!("<{}>", self.describe())
    }
}

struct User {      name: String }
struct TableData { rows: u64 }

impl Describable for User {
    fn describe(&self) -> String { format!("user {}", self.name) }
}

impl Describable for TableData {
    fn describe(&self) -> String { format!("{} rows", self.rows) }
}

fn main() {
    let u = User { name: "bob".into() };
    let t = TableData { rows: 42 };
    println!("{}", u.describe());   // user bob
    println!("{}", t.label());      // <42 rows>  (label comes from the default)
}
```

### 11.5 Trait objects — runtime polymorphism (the "interface" you call)

When you need a collection of *different* types, box them up as trait objects:
`Box<dyn Trait>` or `&dyn Trait`.

```rust
fn print_all(items: Vec<Box<dyn Describable>>) {
    for item in &items {
        println!("{}", item.describe());   // each calls ITS OWN implementation
    }
}

fn main() {
    let items: Vec<Box<dyn Describable>> = vec![
        Box::new(User { name: "carol".into() }),
        Box::new(TableData { rows: 7 }),
    ];
    print_all(items);
}
```

```
user carol
7 rows
```

`Box<dyn Trait>` is how Rust does "one base pointer, many behaviors" — the
closest equivalent to subclassing, but with the behaviors agreed up front in the
trait.

### 11.6 Composition beats inheritance

Instead of `class Dog extends Animal`, Rust composes:

```rust
struct Animal { energy: i32 }

struct Dog { animal: Animal, name: String }   // has-a, not is-a

impl Dog {
    fn name(&self) -> &str { &self.name }
    fn energy(&self) -> i32 { self.animal.energy }   // delegate to the part
    fn bark(&mut self) {
        self.animal.energy -= 10;
        println!("woof ({} energy)", self.animal.energy);
    }
}
```

This is intentional: deep inheritance hierarchies are error-prone, and Rust pushes
you toward small structs + reusable traits instead.

### 11.7 Handy shortcuts: `#[derive]`

Common traits that *would* be boilerplate are auto-generated:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
struct Point { x: i32, y: i32 }

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();                 // from Clone
    println!("{a:?}");                 // from Debug — prints the struct
    assert_eq!(a, b);                  // from PartialEq
}
```

This is exactly how NimbleDB marks its `Value` and `TableSchema` types for
serialization:

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
enum Value {
    Integer(i32),
    Text(String),
    Null,
}
```

---

## 12. Where to go next

- **Ownership (deep dive):** https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- **The Book (free):** https://doc.rust-lang.org/book/
- **Practical exercises:** https://exercism.org/tracks/rust
- **NimbleDB internals:** `crates/nimbledb-core/src/storage/` — pages are arrays of bytes, tuples are serialized with bincode, and the `PageGuard` in `buffer_pool.rs` is a real-world example of ownership + borrowing.