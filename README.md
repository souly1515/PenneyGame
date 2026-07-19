# Penney's Game (in Rust)

A small simulation project to imperically test [Penney's Game](https://en.wikipedia.org/wiki/Penney%27s_game).
As well as play around with Rust

## Why this exists

I ran into Penney's Game as a thought experiment and, like most "surprising"
statistics claims, I was skeptical. The setup: two players each pick a
sequence of coin flips (e.g. `HHT` vs `THH`), a fair coin is flipped
repeatedly, and whoever's sequence appears first in the stream wins. The
claim is that for any sequence the first player picks, the second player can
always pick a different sequence that is *more likely to win* — despite the
coin being perfectly fair and both sequences being equally likely to occur
"in isolation."

That felt wrong to me. So instead of just reading about it, I'm building a
simulator to run the actual trials myself and see whether the numbers hold
up.

This is also my first project in **Rust**, so a secondary goal here is just
to get comfortable with the language — ownership, pattern matching, cargo,
testing, etc. — by building something with a clear, checkable outcome.

I spent about half a day working on this, exploring Rust and debugging.

## What it does

- Generates moving window of fair coin flips (H/T).
- Tracks what is in the current window and mark accordingly which permutation it is (will only be marked once per iteration).
- When the window hits the P1 choson, the iteration is complete and we start again.
- Once all iterations is complete, we generate a report as to what sequences came up first, and the win percentage for each sequence

## Usage

```bash
cargo run -- --trials 100000 --player1 THH
```


## Goals / TODO

- [x]  Core simulation engine (sequence generation + matching)
- [x]  CLI for specifying sequences and trial count
- [x]  Generate a report summarizing which sequence came up first and the win percentage for each
- [x]  Benchmark performance
- [x]  Parallelize trials
- [x]  Write up findings — did Penney's Game hold up, or not?

## Findings - Penney Game

Implemented the solution as a rolling window where I only store the last 3 rolls.

The strategy of intercepting p1's winning move by choosing X12, is in fact the best strategy.
What surprised me what that the choice of X also changes the odds of winning. 
In the example of TTH. One run gave the following results

TTT: 249902, 49.9804%
HTT: 374884, 74.9768%
THT: 166448, 33.2896%
HHT: 250011, 50.0022%
TTH: Chosen
HTH: 187388, 37.4776%
THH: 166520, 33.304%
HHH: 150198, 30.0396%

Even though TTT also intercepts p1's choice, just the odds of rolling T 3 times in a row is statistically unlikely enough that it balances out to a 1:1 odds of winning

With THH the results are as follows
TTT: 199971, 39.9942%
HTT: 250023, 50.0046%
THT: 249823, 49.9646%
HHT: 125336, 25.067202%
TTH: 333573, 66.7146%
HTH: 249831, 49.9662%
THH: Chosen
HHH: 62831, 12.5662%

What is weird to me is that even though TTH and HTH both intercepts p1's choice, HTH has even odds, while TTH has 2/3 chance of winning.
It seems like from wikipedia
```
An easy way to remember the sequence is for the second player to start with the opposite of the middle choice of the first player, then follow it with the first player's first two choices.

So for the first player's choice of 1-2-3
the second player must choose (not-2)-1-2
where (not-2) is the opposite of the second choice of the first player.

An intuitive explanation for this result is that in any case that the sequence is not immediately the first player's choice, the chances for the first player getting their sequence-beginning, the opening two choices, are usually the chance that the second player will be getting their full sequence. So the second player will most likely "finish before" the first player.
```
The final paragraph does not seem fully explain what is going on, and would warrent more investigation

## Findings - Rust and concurrency
Rust feels different from C++. it looks like it does alot of things for you, and it also seems pretty fast. Navigating the thread system as a someone unfamiliar with the language is quite a nightmare however,
with ownership transfers, and atomic shared pointers.

In my initial implementation with multi threading, I incremented the results directly. This resulted in a much slower implementation where it took about 7s to complete 5 000 000 iterations. 
The bottleneck was the constant locking and memory contention with the results array. Some evidence to support this would be that increasing the threads from 8 to 32 did not improve performance much.

So I created a local variable to store the result, before incrementing the results once. This allowed for better concurrency as there is no need to write back until the work is completed.
The speed after this is about 6.6s to complete 50 000 000 iterations, when i spawn 128 threads. There seems to be some diminishing returns with the number of threads, which is to be expected as I already hit the thread
limit of my CPU.
There might be some further improvements to be made, but I think i am bottlenecked by the rand function at this stage.

The final speed after switching to release with o3 optimization is 2.17s to run 500 000 000 iterations