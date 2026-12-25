/* Smoke test of the C library. C99. The gate compiles and runs it. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_geotech.h"

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

int main(void) {
    size_t size = rm_geotech_settings_size();
    size_t align = rm_geotech_settings_align();
    CHECK(size > 0 && align > 0);
    /* aligned block from the caller: over-allocate and round up */
    unsigned char *raw = malloc(size + align);
    CHECK(raw != NULL);
    void *s = (void *)(((uintptr_t)raw + align - 1) / align * align);
    rm_geotech_detail d;
    CHECK(rm_geotech_settings_default(NULL, &d) == RM_GEOTECH_ERR_NULL_POINTER);
    CHECK(rm_geotech_settings_default(s, &d) == RM_GEOTECH_OK);
    CHECK(rm_geotech_settings_validate(s, &d) == RM_GEOTECH_OK);

    rm_geotech_measured m;
    const char *key = "constants.speed_of_light";
    CHECK(rm_geotech_settings_get(s, key, strlen(key), &m, &d) == RM_GEOTECH_OK);
    CHECK(m.value == 299792458.0 && m.std_dev == 0.0);

    const char *yaml = "geotech:\n  constants.speed_of_light: 3e8\n";
    size_t applied = 0;
    CHECK(rm_geotech_settings_apply_yaml(s, yaml, strlen(yaml), &applied, &d) == RM_GEOTECH_OK);
    CHECK(applied == 1);
    CHECK(rm_geotech_settings_get(s, key, strlen(key), &m, &d) == RM_GEOTECH_OK);
    CHECK(m.value == 3e8);

    const char *bad = "geotech:\n  constants.gravity: 1\n";
    CHECK(rm_geotech_settings_apply_yaml(s, bad, strlen(bad), &applied, &d) == RM_GEOTECH_ERR_CFG_UNKNOWN_KEY);
    CHECK(d.line == 2 && d.kind == RM_GEOTECH_ERR_CFG_UNKNOWN_KEY);
    CHECK(rm_geotech_settings_get(s, key, strlen(key), &m, &d) == RM_GEOTECH_OK && m.value == 3e8);

    size_t need = 0;
    CHECK(rm_geotech_settings_yaml(s, NULL, 0, &need, &d) == RM_GEOTECH_ERR_BUFFER_TOO_SMALL);
    char *buf = malloc(need);
    CHECK(buf != NULL);
    CHECK(rm_geotech_settings_yaml(s, buf, need, &need, &d) == RM_GEOTECH_OK);
    CHECK(strncmp(buf, "geotech:\n", 9) == 0);
    uint64_t fp = 0;
    CHECK(rm_geotech_settings_fingerprint(s, &fp, &d) == RM_GEOTECH_OK && fp != 0);
    CHECK(rm_geotech_settings_info_count() > 0);
    free(buf);
    free(raw);
    puts("smoke ok");
    return 0;
}
