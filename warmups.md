# Warm-up answers

Make a prediction on the last slide, then open the matching question. Each answer explains the lecture example.

## Exercise 01

<details>
<summary>Check for a free slot · What do the two weight checks return?</summary>

The results are `true` and `false`. Only the first result changes with `<`, since the weight equals the limit.

</details>

## Exercise 02

<details>
<summary>Choose a batch size · What happens when the size check runs before the closing check?</summary>

It sells `4`. The first condition succeeds, so the check for a closed desk never runs.

</details>

## Exercise 03

<details>
<summary>Count slow requests · How many readings meet the cutoff?</summary>

The count reaches `3`. The first value equals 9, both eights pass, and 12 leaves the counter unchanged.

</details>

## Exercise 04

<details>
<summary>Split a payload · How many boxes fill up? What if the capacity is zero?</summary>

`[3, 3]` leaves `0` books. A capacity of zero leaves the remaining count unchanged on every iteration, so the loop cannot finish.

</details>

## Exercise 05

<details>
<summary>Hand off a job list · Which variable owns the stamped pages?</summary>

`ready` holds `["cover", "seal"]`. Passing the vector by value moved it into the function. Reading `batch` afterward fails to compile.

</details>

## Exercise 06

<details>
<summary>Look up a tag · Which slice contains A1?</summary>

The counts are `0` and `1`. The first borrow starts at the second entry. Reading it leaves the full row intact.

</details>

## Exercise 07

<details>
<summary>Reset counters in place · Which tank gets two top-ups?</summary>

The first call leaves `[5, 3, 5]`. The second produces `[5, 5, 7]`. Only the middle tank receives both top-ups.

</details>

## Exercise 08

<details>
<summary>Fit text into a byte budget · What fits in two bytes? What fits in three?</summary>

Two bytes fit only `"a"`. The letter `é` occupies bytes 1 and 2, so three bytes fit `"aé"`.

</details>

## Exercise 09

<details>
<summary>Reserve buffer space · How much does the cart cost after adding two items? Does a second call to total() change the bill?</summary>

`20` both times. Adding two changes `items` to 5. Each call to `total()` reads the same two fields and computes `5 * 4`.

</details>

## Exercise 10

<details>
<summary>Apply a text edit · What do Flat(3) and PerItem(3) cost for four items?</summary>

`Flat(3)` costs `3` for the whole basket. `PerItem(3)` costs `3 * 4 = 12`. The variant selects the calculation.

</details>

## Exercise 11

<details>
<summary>Find the first excess · What does each pop() return for vec![0, 8]?</summary>

`Some(8)`, `Some(0)`, then `None`. The vector holds a real zero on the second call. Only the third call finds it empty.

</details>

## Exercise 12

<details>
<summary>Parse image dimensions · What does is_even return for 0, 7 and -2?</summary>

`"0"` gives `Ok(true)`. `"7"` gives `Ok(false)`. `"-2"` gives `Err` because `u16` only accepts nonnegative integers. The `?` returns the error before the parity check.

</details>

## Exercise 13

<details>
<summary>Total bytes by worker · What counts remain after red, blue, red, red?</summary>

`red` has `3` and `blue` has `1`. Calling `or_insert(0)` again for `red` returns its previous count, so the next increment continues from there.

</details>

## Exercise 14

<details>
<summary>Compute time offsets · Which value does next() consume and which remain?</summary>

`next()` yields `Some(6)`. Collecting the rest gives `[8]`. The first call consumes the 0 and the 3. Collection then skips the 1 and doubles the 4.

</details>

## Exercise 15

<details>
<summary>Keep recent events · Who leaves first and who stays in line?</summary>

D leaves first. `[A, B, C]` remains. Adding D to the front makes D the next person served even though C joined earlier.

</details>

## Exercise 16

<details>
<summary>Borrow a display label · Can the result outlive the local string?</summary>

No. The signature allows either input to supply the result. The borrow of `local` must last through the print, even though this particular comparison would pick `"ant"`. Print inside the block or move the owner outside.

</details>

## Exercise 17

<details>
<summary>Order two values · Which comes first for integers and for strings?</summary>

`9` comes first numerically. `"12"` comes first as text because the byte for `1` precedes the byte for `9`. The type determines the ordering.

</details>

## Exercise 18

<details>
<summary>Price a batch · What is the combined area of the two rectangles?</summary>

`22` square units. The loop asks each rectangle for its area, then adds `10 + 12`.

</details>

## Exercise 19

<details>
<summary>Read a log · How many empty lines does the reader see?</summary>

`2`. The four lines are `"a"`, `""`, `"b"` and `""`. Each newline ends the current line. The final newline adds no extra line after it.

</details>

## Exercise 20

<details>
<summary>Parse a command · Which error does SET x y produce?</summary>

`Err("fields")`. Three words fail the two-field check, so the parser never tries to convert `x`.

</details>

## Exercise 21

<details>
<summary>Join two workers · What pair prints if the right worker finishes first?</summary>

`(6, 1)`. Each handle refers to one worker. Joining left first waits for its result even if right has already finished.

</details>

## Exercise 22

<details>
<summary>Collect worker messages · What happens to the queued scores after the sender exits?</summary>

The receiver yields `8`, then `3`, then stops. The queue keeps both messages even after the last sender goes away.

</details>

## Exercise 23

<details>
<summary>Share a counter · Does the order of the deposits change the total?</summary>

`23`. The second worker reads the value left by the first. Either `10 + 5 + 8` or `10 + 8 + 5` gives `23`.

</details>

## Exercise 24

<details>
<summary>Merge worker logs · Which bins have conflicting colors?</summary>

Only `A` conflicts. It was seen as both red and blue. The two identical observations of `B` agree. Another red scan of `A` cannot erase its earlier blue scan.

</details>
