/* Linked FIRST into every fuzz binary (via mayhem/cc-anchor.sh) so the first .debug_info CU is DWARF 3.
   rustc's precompiled ASan runtime carries DWARF 5 CUs and would otherwise come first (SPEC 6.2 item 10). */
int __mayhem_dwarf3_anchor;
