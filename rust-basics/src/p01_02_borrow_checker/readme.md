## Borrow checker
The **borrow checker** ensures that references are used safely. A key point is that **it only matters when the reference is used later**. If a reference is never used again, the borrow checker allows operations on the original data that would otherwise be restricted.

### Rules
- Multiple immutable references (`&`) can exist at the same time.
- An immutable reference (`&`) and a mutable reference (`&mut`) can NOT exist at the same time if their usage overlaps.
- Only one mutable reference (`&mut`) can exist at a time if it is being used.
