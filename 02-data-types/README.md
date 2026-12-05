# Rust Fundamentals #2: Data Types

## Table of Contents

- [Introduction to Data Types](#introduction-to-data-types)
- [Data Type Categories](#data-type-categories)
- [Scalar Types](#scalar-types)
  - [Integer](#integer)
  - [Floating-Point](#floating-point)
  - [Boolean](#boolean)
  - [Character](#character)
- [Compound Types](#compound-types)
  - [Tuple](#tuple)
  - [Array](#array)
- [Type Inference](#type-inference)
- [Type Casting](#type-casting)
- [Summary](#summary)

## Introduction to Data Types

Data types define what kind of values a variable can store and how those values can be used in a program.

In Rust, every value has a specific data type. The compiler uses this information to determine memory requirements and validate operations performed on the value.

Rust is a **statically typed** language, meaning that data types must be determined during compilation.

However, Rust provides a feature called **type inference**, which allows the compiler to automatically determine the type based on how a value is initialized or used.

## Data Type Categories

Rust provides two main categories of data types:

- **Scalar Types**: Represent a single value.
- **Compound Types**: Group multiple values into one type.

Let's explore each category.

## Scalar Types

Scalar types represent individual values. Rust provides four primary scalar types.

### Integer

Integer types represent whole numbers without decimal points.

Rust supports **signed** and **unsigned** integers.

| Type | Description |
| --- | --- |
| `i8` | Signed 8-bit integer |
| `i16` | Signed 16-bit integer |
| `i32` | Signed 32-bit integer |
| `i64` | Signed 64-bit integer |
| `i128` | Signed 128-bit integer |
| `isize` | Signed integer based on platform architecture |
| `u8` | Unsigned 8-bit integer |
| `u16` | Unsigned 16-bit integer |
| `u32` | Unsigned 32-bit integer |
| `u64` | Unsigned 64-bit integer |
| `u128` | Unsigned 128-bit integer |
| `usize` | Unsigned integer based on platform architecture |

Example:

```rust
fn main() {
    let temperature: i32 = -42;
    let total_users: u32 = 100;

    println!("Temperature: {}", temperature);
    println!("Total users: {}", total_users);
}
```

Signed integers can store positive and negative values, while unsigned integers can only store zero and positive values.

### Floating-Point

Floating-point types are used to represent numbers with decimal fractions.

Rust provides two floating-point types:

- `f32`: 32-bit floating-point number.
- `f64`: 64-bit floating-point number.

The default floating-point type in Rust is `f64`.

Example:

```rust
fn main() {
    let pi: f64 = 3.14159;
    let price: f32 = 19.99;

    println!("Pi: {}", pi);
    println!("Price: {}", price);
}
```

### Boolean

The Boolean type represents logical values.

Rust has two possible Boolean values:

- `true`
- `false`

Boolean values are commonly used in conditional statements and logical expressions.

Example:

```rust
fn main() {
    let is_active: bool = true;
    let is_admin: bool = false;

    println!("Active: {}", is_active);
    println!("Admin: {}", is_admin);
}
```

### Character

The `char` type represents a single Unicode character.

Characters are written using single quotation marks (`'`).

Unlike strings, a `char` stores exactly one Unicode scalar value.

Example:

```rust
fn main() {
    let letter: char = 'A';
    let symbol: char = '★';
    let emoji: char = '😎';

    println!("Letter: {}", letter);
    println!("Symbol: {}", symbol);
    println!("Emoji: {}", emoji);
}
```

## Compound Types

Compound types allow multiple values to be grouped into a single variable.

Rust provides two fundamental compound types:

- **Tuple**
- **Array**

### Tuple

A tuple groups multiple values together. Each element can have a different data type.

Tuples have a fixed length, which is determined when they are created.

Example:

```rust
fn main() {
    let person: (&str, i32, bool) = ("Andi", 25, true);

    println!("Name: {}", person.0);
    println!("Age: {}", person.1);
    println!("Active: {}", person.2);
}
```

In this example:

- `person.0` accesses the name.
- `person.1` accesses the age.
- `person.2` accesses the Boolean value.

Rust also supports **tuple destructuring**:

```rust
fn main() {
    let person = ("Andi", 25, true);

    let (name, age, is_active) = person;

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Active: {}", is_active);
}
```

### Array

An array stores multiple values of the same data type.

Unlike a vector, an array has a fixed length that cannot be changed after initialization.

Example:

```rust
fn main() {
    let numbers: [i32; 3] = [10, 20, 30];

    println!("First number: {}", numbers[0]);
    println!("Second number: {}", numbers[1]);
    println!("Third number: {}", numbers[2]);
}
```

The array declaration `[i32; 3]` means that the array contains three elements, each with the `i32` type.

You can also initialize an array with repeated values:

```rust
fn main() {
    let scores = [0; 5];

    println!("{:?}", scores);
}
```

The expression `[0; 5]` creates an array containing five elements, all initialized to `0`.

## Type Inference

Rust can determine variable types automatically by examining their assigned values and usage.

This feature is known as **type inference**.

Example:

```rust
fn main() {
    let age = 25;
    let pi = 3.14;
    let username = "rustacean";

    println!("Age: {}", age);
    println!("Pi: {}", pi);
    println!("Username: {}", username);
}
```

In this example, Rust determines the types automatically:

- `age` is inferred as `i32`.
- `pi` is inferred as `f64`.
- `username` is inferred as `&str`.

Although type inference is convenient, you can explicitly declare types whenever necessary.

## Type Casting

Sometimes a program needs to convert a value from one numeric type into another.

Rust provides the `as` keyword for explicit type conversion.

Example:

```rust
fn main() {
    let number: i32 = 10;

    let decimal: f64 = number as f64;

    println!("Integer: {}", number);
    println!("Floating-point: {}", decimal);
}
```

The `as` keyword converts the `i32` value into an `f64` value.

> **Note:** Converting between numeric types can sometimes change or lose information, especially when converting from a larger range to a smaller one.

## Summary

In this lesson, we explored the fundamental data types available in Rust.

Here are the main concepts covered:

- **Integer**: Represents whole numbers, including signed (`i8`–`i128`, `isize`) and unsigned (`u8`–`u128`, `usize`) values.
- **Floating-Point**: Represents decimal numbers (`f32` and `f64`).
- **Boolean**: Represents logical values (`true` and `false`).
- **Character**: Represents a single Unicode character (`char`).
- **Tuple**: Groups multiple values of potentially different types with a fixed length.
- **Array**: Stores multiple values of the same type with a fixed length.
- **Type Inference**: Allows the compiler to automatically determine variable types.
- **Type Casting**: Uses the `as` keyword for explicit conversion between numeric types.
