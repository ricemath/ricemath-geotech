/* Example of the C library: settings from a .yml text, a batch call, a status. C99. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_geotech.h"

int main(void) {
    size_t size = rm_geotech_settings_size();
    size_t align = rm_geotech_settings_align();
    unsigned char *raw = malloc(size + align);
    if (raw == NULL) return 1;
    void *settings = (void *)(((uintptr_t)raw + align - 1) / align * align);
    rm_geotech_detail d;
    if (rm_geotech_settings_default(settings, &d) != RM_GEOTECH_OK) return 1;

    const char *yml = "geotech:\n  constants.speed_of_light: 3e8\n";
    size_t applied = 0;
    if (rm_geotech_settings_apply_yaml(settings, yml, strlen(yml), &applied, &d) != RM_GEOTECH_OK) return 1;
    printf("applied %zu setting\n", applied);

    /* A catalogue of 4 samples: specific gravity and void ratio. The last void ratio is invalid. */
    double gs[4] = {2.65, 2.70, 2.60, 2.65};
    double e[4] = {0.50, 0.75, 1.00, -1.0};
    double out[4] = {0, 0, 0, 0};
    size_t bad = 0;
    int32_t st = rm_geotech_unit_weight_dry_batch(settings, gs, e, 4, out, &bad, &d);
    printf("status %d bad_index %zu argument %s\n", (int)st, bad, d.argument);
    for (int i = 0; i < 3; i++) printf("dry unit weight %d: %.1f N/m3\n", i, out[i]);

    /* A pointer error: the outputs stay as they are. */
    st = rm_geotech_darcy_velocity_batch(NULL, gs, 4, out, NULL, &d);
    printf("status %d\n", (int)st);
    free(raw);
    return 0;
}
