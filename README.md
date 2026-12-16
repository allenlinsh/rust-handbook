# Rust handbook

Work through 24 exercises in order. Start with a capacity check and finish by merging logs from concurrent workers. The exercises use the Rust standard library and Cargo.

## Start

Install [Rust with rustup](https://rustup.rs/). Read the [first lecture](slides/ex01_free_slots.pdf), predict the last example, then open [01 · Check for a free slot](exercises/ex01_free_slots.rs). Run this from the repository root.

```sh
cargo test --test ex01_free_slots
```

Two checks pass and two fail in the starter. Read the failing cases, edit `has_room`, then rerun the command. Keep `pub` on the function so the tests can call it. In later exercises, replace `todo!()` with your implementation.

| To | Run |
| --- | --- |
| Stop at the first unfinished exercise | `cargo test` |
| Run one exercise by filename without the extension | `cargo test --test ex08_byte_budget` |
| Run all exercises, including those after a failure | `cargo test --no-fail-fast` |

## Exercises

Each PDF works through a different example. The blue heading links to the starter. Check your prediction in the [warm-up answers](warmups.md) and compare your code with the [solutions](solutions/) after your attempt.

| Unit | Lecture | Exercise |
| --- | --- | --- |
| Functions and loops | [01 · Functions and comparisons](slides/ex01_free_slots.pdf) | [Check for a free slot](exercises/ex01_free_slots.rs) |
|  | [02 · Branch order](slides/ex02_batch_size.pdf) | [Choose a batch size](exercises/ex02_batch_size.rs) |
|  | [03 · Loops over slices](slides/ex03_slow_requests.pdf) | [Count slow requests](exercises/ex03_slow_requests.rs) |
|  | [04 · Growing a vector](slides/ex04_packet_sizes.pdf) | [Split a payload](exercises/ex04_packet_sizes.rs) |
| Ownership and borrowing | [05 · Moving owned values](slides/ex05_handoff.pdf) | [Hand off a job list](exercises/ex05_handoff.rs) |
|  | [06 · Shared references](slides/ex06_tag_lookup.pdf) | [Look up a tag](exercises/ex06_tag_lookup.rs) |
|  | [07 · Mutable slices](slides/ex07_clear_counters.pdf) | [Reset counters in place](exercises/ex07_clear_counters.rs) |
|  | [08 · UTF-8 boundaries](slides/ex08_byte_budget.pdf) | [Fit text into a byte budget](exercises/ex08_byte_budget.rs) |
| Types and errors | [09 · Structs and methods](slides/ex09_buffer.pdf) | [Reserve buffer space](exercises/ex09_buffer.rs) |
|  | [10 · Enums and match](slides/ex10_text_edits.pdf) | [Apply a text edit](exercises/ex10_text_edits.rs) |
|  | [11 · Optional values](slides/ex11_first_excess.pdf) | [Find the first excess](exercises/ex11_first_excess.rs) |
|  | [12 · Parsing with Result](slides/ex12_dimensions.pdf) | [Parse image dimensions](exercises/ex12_dimensions.rs) |
| Collections and lifetimes | [13 · Counting with a hash map](slides/ex13_worker_totals.pdf) | [Total bytes by worker](exercises/ex13_worker_totals.rs) |
|  | [14 · Iterators and closures](slides/ex14_offsets.pdf) | [Compute time offsets](exercises/ex14_offsets.rs) |
|  | [15 · A queue with two ends](slides/ex15_recent_events.pdf) | [Keep recent events](exercises/ex15_recent_events.rs) |
|  | [16 · Lifetimes of borrowed results](slides/ex16_label.pdf) | [Borrow a display label](exercises/ex16_label.rs) |
| Traits and input | [17 · Generic functions and Ord](slides/ex17_ordered_pairs.pdf) | [Order two values](exercises/ex17_ordered_pairs.rs) |
|  | [18 · Implementing a trait](slides/ex18_job_cost.pdf) | [Price a batch](exercises/ex18_job_cost.rs) |
|  | [19 · Buffered input](slides/ex19_read_lines.pdf) | [Read a log](exercises/ex19_read_lines.rs) |
|  | [20 · Slice patterns](slides/ex20_parse_command.pdf) | [Parse a command](exercises/ex20_parse_command.rs) |
| Concurrency | [21 · Threads and join handles](slides/ex21_join_workers.pdf) | [Join two workers](exercises/ex21_join_workers.rs) |
|  | [22 · Channels](slides/ex22_collect_messages.pdf) | [Collect worker messages](exercises/ex22_collect_messages.rs) |
|  | [23 · Shared state with Arc and Mutex](slides/ex23_shared_counter.pdf) | [Share a counter](exercises/ex23_shared_counter.rs) |
|  | [24 · Combining worker results](slides/ex24_run_report.pdf) | [Merge worker logs](exercises/ex24_run_report.rs) |

Commit your edits in `exercises/` on a study branch to resume on another machine. The original [Rustlings exercises and progress](https://github.com/allenlinsh/rust-handbook/tree/archived) are on `archived`.

The [lecture sources](slides/source/) are editable. Rebuild the PDFs with `uv run slides/build.py`.
