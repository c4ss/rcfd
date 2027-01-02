# Brief: F-1759, the verdict on cycles says where

Issued: 2027-01-01, by the lead, from a complaint of users about trial 15
Size (lead): not given; not given; not given; not given; 154218

## Task

1. The verdict of `[yielding]` says where: for each cycle the place of the largest added plastic strain, and how much volume still added strain.
2. What lies at a cut face is named apart. How far "at the cut" reaches is decided by registration. Shown on a general case: a cut no longer decides the verdict, and real yielding away from it is still found. Planted fault: the region takes too much.
3. Find the cause of an absurd pressure at one node of a tie. If it is a tiny area, give extremes over nodes with a sensible area and say how many were left out. Do not hide a real force. Look whether contacts have the same.

New fields are added. Keys that exist keep their meaning, except that the verdict leaves out the cut; the record says so.

## Reading list

- crates/rcfd-api/src/solid_case/yielding.rs 26239
- crates/rcfd-api/src/solid_case/bodies.rs 62261
- crates/rcfd-fem/src/tie/interference.rs 11717
- crates/rcfd-fem/src/contact/fields.rs 13276
- docs/adr/1793-f1737-registration-a-tie-takes-an-interference.md 10672
- docs/adr/1794-f1738-registration-metal-that-yields-in-a-solid-case.md 30053
