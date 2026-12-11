/* Simulate a missing system SQLite library without modifying the host system. */
#define _GNU_SOURCE
#include <link.h>
#include <stddef.h>
#include <string.h>
unsigned int la_version(unsigned int version) {
    (void)version;
    return LAV_CURRENT;
}
char *la_objsearch(const char *name, uintptr_t *cookie, unsigned int flag) {
    (void)cookie;
    (void)flag;
    return strstr(name, "libsqlite3") ? NULL : (char *)name;
}
