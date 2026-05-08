# Fibonacci Generator

A command-line Fibonacci number calculator written in Rust.

## What it does

Takes a position number from the user and returns the Fibonacci number at that
position. The program validates input and loops until a valid number between
0 and 93 is entered.

## How to run

cargo run

Then enter a number between 0 and 93 when prompted.

## Example output

Enter a position number for the Fibonacci Sequence:
10
F(10) = 55

## Limitations

The maximum position is 93. This is because the return type is u64, which can
hold a maximum value of approximately 18.4 quintillion. F(94) exceeds that
limit and causes an integer overflow.

## Concepts learned

- Functions with parameters and return types
- loop with break to keep asking until valid input is received
- match with Ok and Err to handle invalid input without crashing
- Integer overflow and why fixed-size types have limits
- Base cases in iterative algorithms

## Built as part of learning Rust

Chapter 3 exercise from The Rust Book.