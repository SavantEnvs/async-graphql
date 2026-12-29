/* Fleet policy (SPEC 6.2 item 15): leak detection off at build time; ASan and halting stay on.
   Linked into every fuzz binary through mayhem/cc-anchor.sh. */
int __lsan_is_turned_off(void) { return 1; }
