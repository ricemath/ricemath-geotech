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

    /* ---- the calls of the modules soil, wall and bearing ---- */
    double o = 0.0;
#define OK(call) CHECK((call) == RM_GEOTECH_OK)
    /* soil */
    OK(rm_geotech_void_ratio_from_porosity(0.375, &o, &d));
    CHECK(o > 0.59 && o < 0.61);
    OK(rm_geotech_porosity_from_void_ratio(0.6, &o, &d));
    OK(rm_geotech_void_ratio_from_volumes(0.6, 1.0, &o, &d));
    OK(rm_geotech_porosity_from_volumes(0.6, 1.6, &o, &d));
    OK(rm_geotech_degree_of_saturation(0.3, 0.6, &o, &d));
    OK(rm_geotech_water_content(0.2, 1.0, &o, &d));
    OK(rm_geotech_saturation_from_water_content(0.2, 2.7, 0.6, &o, &d));
    OK(rm_geotech_unit_weight_dry(2.7, 0.6, &o, &d));
    OK(rm_geotech_unit_weight_dry_with(s, 2.7, 0.6, &o, &d));
    OK(rm_geotech_unit_weight_moist(2.7, 0.6, 0.5, &o, &d));
    OK(rm_geotech_unit_weight_moist_with(s, 2.7, 0.6, 0.5, &o, &d));
    OK(rm_geotech_unit_weight_saturated(2.7, 0.6, &o, &d));
    OK(rm_geotech_unit_weight_saturated_with(s, 2.7, 0.6, &o, &d));
    OK(rm_geotech_unit_weight_buoyant(2.7, 0.6, &o, &d));
    double plain_buoyant = o;
    OK(rm_geotech_unit_weight_buoyant_with(s, 2.7, 0.6, &o, &d));
    CHECK(o == plain_buoyant);
    rm_geotech_unit_weights_result uw;
    OK(rm_geotech_unit_weights(2.7, 0.6, 0.5, &uw, &d));
    OK(rm_geotech_unit_weights_with(s, 2.7, 0.6, 0.5, &uw, &d));
    CHECK(uw.buoyant == plain_buoyant);
    OK(rm_geotech_relative_density_value(0.6, 0.9, 0.4, &o, &d));
    rm_geotech_relative_density_result rd;
    OK(rm_geotech_relative_density(1.0, 0.9, 0.4, &rd, &d));
    CHECK(rd.outside_limits == 1);
    OK(rm_geotech_effective_vertical_stress(1e5, 2e4, &o, &d));
    CHECK(o == 8e4);
    OK(rm_geotech_darcy_velocity(1e-5, 0.5, &o, &d));
    OK(rm_geotech_darcy_flow(1e-5, 0.5, 2.0, &o, &d));
    OK(rm_geotech_seepage_velocity(1e-5, 0.5, 0.4, &o, &d));
    rm_geotech_seepage sp;
    OK(rm_geotech_darcy_seepage(1e-5, 0.5, 2.0, 0.4, &sp, &d));
    OK(rm_geotech_critical_hydraulic_gradient(2.7, 0.6, &o, &d));
    OK(rm_geotech_exit_gradient_safety(1.0, 0.5, &o, &d));
    OK(rm_geotech_mohr_coulomb_shear_strength(1e4, 1e5, 0.5, &o, &d));
    OK(rm_geotech_mohr_coulomb_safety(3e5, 1e5, 1e4, 0.5, &o, &d));
    const double thick[2] = {2.0, 3.0}, gam[2] = {18000.0, 20000.0}, perm[2] = {1e-4, 1e-6};
    rm_geotech_stress_profile sprof;
    OK(rm_geotech_layered_vertical_stress(thick, gam, 2, 2.0, 4.0, &sprof, &d));
    CHECK(sprof.total == 76000.0);
    OK(rm_geotech_layered_vertical_stress_with(s, thick, gam, 2, 2.0, 4.0, &sprof, &d));
    rm_geotech_equivalent_permeability_result eqp;
    OK(rm_geotech_equivalent_permeability(thick, perm, 2, &eqp, &d));
    /* a wrong input gives a status */
    CHECK(rm_geotech_void_ratio_from_porosity(-1.0, &o, &d) == RM_GEOTECH_ERR_OUT_OF_RANGE);
    /* a changed setting changes a result of a _with call */
    CHECK(rm_geotech_settings_set(s, "unit_weight_water", 17, 10000.0, 0.0, &d) == RM_GEOTECH_OK);
    OK(rm_geotech_unit_weight_buoyant_with(s, 2.7, 0.6, &o, &d));
    CHECK(o != plain_buoyant);
    /* wall */
    rm_geotech_earth_pressure_coefficients kk;
    OK(rm_geotech_rankine_ka(0.5, 0.0, &o, &d));
    OK(rm_geotech_rankine_kp(0.5, 0.0, &o, &d));
    OK(rm_geotech_rankine_coefficients(0.5, 0.0, &kk, &d));
    OK(rm_geotech_rankine_tension_crack_depth(1e4, 18000.0, 0.33, &o, &d));
    OK(rm_geotech_coulomb_ka(0.5, 0.2, 0.0, 0.0, &o, &d));
    OK(rm_geotech_coulomb_kp(0.5, 0.2, 0.0, 0.0, &o, &d));
    OK(rm_geotech_coulomb_coefficients(0.5, 0.2, 0.0, 0.0, &kk, &d));
    OK(rm_geotech_at_rest_coefficient(0.5, 1.0, &o, &d));
    OK(rm_geotech_mononobe_okabe_ka(0.5, 0.2, 0.0, 0.0, 0.1, 0.0, &o, &d));
    OK(rm_geotech_mononobe_okabe_kp(0.5, 0.2, 0.0, 0.0, 0.1, 0.0, &o, &d));
    OK(rm_geotech_mononobe_okabe_force(0.5, 0.2, 0.0, 0.0, 0.1, 0.0, 18000.0, 5.0, &o, &d));
    OK(rm_geotech_overturning_safety_factor(2e5, 1e5, &o, &d));
    CHECK(o == 2.0);
    OK(rm_geotech_sliding_safety_factor(1e5, 0.5, 0.0, 2.0, 0.0, 3e4, &o, &d));
    OK(rm_geotech_eccentricity(2.0, 1.5e5, 1e5, 1e5, &o, &d));
    OK(rm_geotech_base_pressure_max(1e5, 2.0, 0.1, &o, &d));
    OK(rm_geotech_base_pressure_min(1e5, 2.0, 0.1, &o, &d));
    rm_geotech_lateral_force lf;
    OK(rm_geotech_rankine_lateral_force(0.33, 18000.0, 5.0, 0.0, 0.0, 1, &lf, &d));
    const rm_geotech_wall_force wf[2] = {{100e3, 0.0, 1.0, 0.0}, {0.0, 40e3, 0.0, 1.5}};
    rm_geotech_wall_stability ws;
    OK(rm_geotech_retaining_wall_stability(wf, 2, 2.0, 0.5, 0.0, 0.0, &ws, &d));
    CHECK(rm_geotech_retaining_wall_stability(wf, 0, 2.0, 0.5, 0.0, 0.0, &ws, &d) == RM_GEOTECH_ERR_OUT_OF_RANGE);
    /* bearing */
    rm_geotech_bearing br;
    OK(rm_geotech_terzaghi_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, 0.5236, RM_GEOTECH_SHAPE_CONTINUOUS, 0, &br, &d));
    CHECK(br.q_ult > 7e5 && br.q_ult < 8e5);
    OK(rm_geotech_terzaghi_bearing_capacity_with(s, 0.0, 18000.0, 18000.0, 2.0, 0.5236, RM_GEOTECH_SHAPE_SQUARE, 1, &br, &d));
    OK(rm_geotech_terzaghi_bearing_capacity_table(s, "ufc_table_5_2", 13, 0.0, 18000.0, 18000.0, 2.0, 0.5236, RM_GEOTECH_SHAPE_CIRCULAR, 0, &br, &d));
    CHECK(rm_geotech_terzaghi_bearing_capacity_table(s, "nope", 4, 0.0, 18000.0, 18000.0, 2.0, 0.5236, 0, 0, &br, &d) == RM_GEOTECH_ERR_CFG_UNKNOWN_SET);
    CHECK(rm_geotech_terzaghi_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, 0.5236, 99, 0, &br, &d) == RM_GEOTECH_ERR_OUT_OF_RANGE);
    OK(rm_geotech_meyerhof_bearing_capacity(10000.0, 20000.0, 18000.0, 2.0, 4.0, 1.5, 0.5236, 0.0, &br, &d));
    OK(rm_geotech_hansen_bearing_capacity(10000.0, 20000.0, 18000.0, 2.0, 3.0, 1.0, 0.4887, 1e6, 0.0, 0.0, 0.0, 0.0, &br, &d));
    OK(rm_geotech_general_bearing_capacity(0.0, 18000.0, 18000.0, 2.0, 30.14, 18.4, 15.67, 1.0, 1.0, 1.0, &br, &d));
    rm_geotech_groundwater_correction gc;
    OK(rm_geotech_groundwater_bearing_correction(18e3, 20e3, 1.0, 2.0, 0.5, &gc, &d));
    OK(rm_geotech_groundwater_bearing_correction_with(s, 18e3, 20e3, 1.0, 2.0, 0.5, &gc, &d));
    rm_geotech_effective_footing_result ef;
    OK(rm_geotech_effective_footing(2.0, 3.0, 0.2, 0.0, &ef, &d));
    CHECK(ef.b == 1.6);
    OK(rm_geotech_gross_factor_of_safety(3e5, 1e5, &o, &d));
    OK(rm_geotech_net_factor_of_safety(3e5, 1e5, 2e4, &o, &d));
    /* settlement */
    OK(rm_geotech_point_load_stress(1e3, 0.5, 1.5, &o, &d));
    OK(rm_geotech_line_load_stress(1e3, 0.5, 1.5, &o, &d));
    OK(rm_geotech_strip_load_stress(1e5, 0.0, 1.0, 2.0, &o, &d));
    OK(rm_geotech_circular_load_stress(1e5, 1.0, 1.0, &o, &d));
    OK(rm_geotech_circular_load_stress_at(1e5, 1.0, 0.5, 1.0, &o, &d));
    OK(rm_geotech_rectangular_corner_stress(1e5, 2.0, 3.0, 1.0, &o, &d));
    OK(rm_geotech_rectangular_load_stress(1e5, 2.0, 3.0, 1.0, 1.0, 1.0, &o, &d));
    OK(rm_geotech_primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100e3, 100e3, 150e3, &o, &d));
    CHECK(rm_geotech_primary_consolidation_settlement(4.0, 0.8, 0.3, 0.05, 100e3, 100e3, 50e3, &o, &d) != RM_GEOTECH_OK);
    OK(rm_geotech_consolidation_time_factor(1e-7, 1e6, 2.0, &o, &d));
    OK(rm_geotech_degree_of_consolidation(0.25, &o, &d));
    OK(rm_geotech_time_factor_from_degree(0.5, &o, &d));
    OK(rm_geotech_degree_of_consolidation_at_depth(1.0, 0.1, &o, &d));
    OK(rm_geotech_degree_of_consolidation_hand(0.25, &o, &d));
    OK(rm_geotech_immediate_elastic_settlement(100e3, 2.0, 10e6, 0.3, 0.56, &o, &d));
    OK(rm_geotech_corner_influence_factor(2.0, &o, &d));
    OK(rm_geotech_centre_influence_factor(2.0, &o, &d));
    OK(rm_geotech_secondary_compression_settlement(0.02, 1.0, 4.0, 1.0, 100.0, &o, &d));
    /* slope */
    OK(rm_geotech_infinite_slope_safety(0.349, 5.0, 18e3, 5e3, 0.5236, &o, &d));
    OK(rm_geotech_infinite_slope_safety_water(0.349, 5.0, 18e3, 20e3, 9.81e3, 5e3, 0.5236, 0.5, &o, &d));
    const rm_geotech_slice sl[1] = {{100.0, 1.0, 0.4, 0.0, 0.0, 0.5}};
    OK(rm_geotech_fellenius_slices(sl, 1, &o, &d));
    rm_geotech_bishop_outcome bo;
    OK(rm_geotech_bishop_simplified_slices(sl, 1, 50, 1e-12, &bo, &d));
    CHECK(bo.converged == 1);
    CHECK(rm_geotech_fellenius_slices(sl, 0, &o, &d) == RM_GEOTECH_ERR_OUT_OF_RANGE);
    rm_geotech_slice cs[20];
    OK(rm_geotech_circle_slices(5.0, 0.6, 3.0, 9.0, 9.5, -1.0, 7.0, 18e3, 5e3, 0.5, 0.0, cs, 20, &d));
    /* pile */
    OK(rm_geotech_pile_alpha_side(0.5, 5e4, 1.2, 10.0, &o, &d));
    double side = o;
    OK(rm_geotech_pile_beta(1.0, 0.5, &o, &d));
    OK(rm_geotech_pile_beta_side(0.3, 1e5, 1.0, 5.0, &o, &d));
    OK(rm_geotech_pile_tip(0.1, 5e4, 9.0, 0.0, 0.0, &o, &d));
    double tip = o;
    OK(rm_geotech_pile_allowable_load(9e5, 3.0, &o, &d));
    OK(rm_geotech_pile_alpha_transition(2.0265e5, 1.01325e5, 0.28, -0.44, &o, &d));
    OK(rm_geotech_pile_block_capacity(3.0, 3.0, 10.0, 5e4, 4.5e5, &o, &d));
    OK(rm_geotech_pile_group_capacity(9.0, 3e5, 0.8, 3e6, &o, &d));
    OK(rm_geotech_pile_total_capacity(&side, 1, tip, &o, &d));
    CHECK(o == side + tip);
    CHECK(rm_geotech_pile_total_capacity(NULL, 1, tip, &o, &d) == RM_GEOTECH_ERR_NULL_POINTER);
    /* liquefaction */
    OK(rm_geotech_cyclic_stress_ratio(0.2, 1e5, 6e4, 0.95, &o, &d));
    double plain_csr = o;
    OK(rm_geotech_cyclic_stress_ratio_with(s, 0.2, 1e5, 6e4, 0.95, &o, &d));
    OK(rm_geotech_magnitude_scaling_factor(6.0, -2.56, &o, &d));
    OK(rm_geotech_magnitude_scaling_factor_set(6.0, "nceer_msf_upper", 15, &o, &d));
    CHECK(rm_geotech_magnitude_scaling_factor_set(6.0, "nope", 4, &o, &d) == RM_GEOTECH_ERR_CFG_UNKNOWN_SET);
    OK(rm_geotech_liquefaction_safety(0.2, 1.5, 0.25, &o, &d));
    CHECK(rm_geotech_settings_set(s, "equivalent_stress_fraction", 26, 0.5, 0.0, &d) == RM_GEOTECH_OK);
    OK(rm_geotech_cyclic_stress_ratio_with(s, 0.2, 1e5, 6e4, 0.95, &o, &d));
    CHECK(o != plain_csr);
    free(buf);
    free(raw);
    puts("smoke ok");
    return 0;
}
