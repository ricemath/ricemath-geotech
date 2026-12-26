/* Wrappers of the functions with an array, a text, a choice or a record. Included by ricemath_geotech_mex.c.
 * Each r_<name> moves the data between MATLAB and the C library; it has no formula of its own.
 * The table that names them is generated (generated/records.inc) by tools/gen_matlab.py. */

static const double kEmptyArray[1] = {0.0};

static double scal(const mxArray* a, const char* arg) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxGetNumberOfElements(a) != 1) {
        fail_arg("length", arg, "one real number is needed");
    }
    return mxGetPr(a)[0];
}

/* A whole number in a double (a choice or a flag); not a whole number is an error of the argument. */
static int32_t whole(const mxArray* a, const char* arg) {
    double v = scal(a, arg);
    if (!(v == floor(v)) || fabs(v) > 1e9) {
        fail_arg("out_of_range", arg, "a whole number is needed");
    }
    return (int32_t)v;
}

static const double* vec(const mxArray* a, const char* arg, size_t* n) {
    if (!mxIsDouble(a) || mxIsComplex(a)) {
        fail_arg("not_finite", arg, "an array of real numbers is needed");
    }
    *n = mxGetNumberOfElements(a);
    return *n ? mxGetPr(a) : kEmptyArray;
}

static void same_len(size_t a, size_t b, const char* arg) {
    if (a != b) {
        fail_arg("length", arg, "arrays have different lengths");
    }
}

static mxArray* record(int n, const char* const* names, const double* v) {
    mxArray* r = mxCreateStructMatrix(1, 1, n, (const char**)names);
    for (int i = 0; i < n; i++) {
        mxSetFieldByNumber(r, 0, i, mxCreateDoubleScalar(v[i]));
    }
    return r;
}

static const char* const F_BEARING[] = {"q_ult", "term_c", "term_q", "term_g", "nc", "nq", "ng", "pc", "pq", "pg"};

static mxArray* bearing_record(const rm_geotech_bearing* b) {
    double v[] = {b->q_ult, b->term_c, b->term_q, b->term_g, b->nc, b->nq, b->ng, b->pc, b->pq, b->pg};
    return record(10, F_BEARING, v);
}

/* The six columns of the slices (weight, width, alpha, u, c, phi) as the array of the C library. */
static rm_geotech_slice* slices_of(const mxArray** in, size_t* n) {
    static const char* const names[6] = {"weight", "width", "alpha", "u", "c", "phi"};
    const double* col[6];
    size_t len[6];
    for (int i = 0; i < 6; i++) {
        col[i] = vec(in[i], names[i], &len[i]);
        same_len(len[0], len[i], names[i]);
    }
    *n = len[0];
    rm_geotech_slice* s = mxCalloc(*n + 1, sizeof(rm_geotech_slice));
    for (size_t k = 0; k < *n; k++) {
        s[k].weight = col[0][k];
        s[k].width = col[1][k];
        s[k].alpha = col[2][k];
        s[k].u = col[3][k];
        s[k].c = col[4][k];
        s[k].phi = col[5][k];
    }
    return s;
}

static int32_t r_unit_weights(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"dry", "moist", "saturated", "buoyant"};
    rm_geotech_unit_weights_result r;
    int32_t st = rm_geotech_unit_weights_with(s, scal(in[0], "gs"), scal(in[1], "e"), scal(in[2], "s"), &r, d);
    double v[] = {r.dry, r.moist, r.saturated, r.buoyant};
    *out = st ? 0 : record(4, f, v);
    return st;
}

static int32_t r_relative_density(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"value", "outside_limits"};
    (void)s;
    rm_geotech_relative_density_result r;
    int32_t st = rm_geotech_relative_density(scal(in[0], "e"), scal(in[1], "e_max"), scal(in[2], "e_min"), &r, d);
    double v[] = {r.value, (double)r.outside_limits};
    *out = st ? 0 : record(2, f, v);
    return st;
}

static int32_t r_darcy_seepage(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"velocity", "flow", "seepage_velocity"};
    (void)s;
    rm_geotech_seepage r;
    int32_t st = rm_geotech_darcy_seepage(scal(in[0], "k"), scal(in[1], "i"), scal(in[2], "area"),
                                          scal(in[3], "porosity"), &r, d);
    double v[] = {r.velocity, r.flow, r.seepage_velocity};
    *out = st ? 0 : record(3, f, v);
    return st;
}

static int32_t r_layered_vertical_stress(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"total", "pore", "effective"};
    size_t n, m;
    const double* t = vec(in[0], "thickness", &n);
    const double* g = vec(in[1], "unit_weight", &m);
    same_len(n, m, "unit_weight");
    rm_geotech_stress_profile r;
    int32_t st = rm_geotech_layered_vertical_stress_with(s, t, g, n, scal(in[2], "water_depth"), scal(in[3], "z"), &r, d);
    double v[] = {r.total, r.pore, r.effective};
    *out = st ? 0 : record(3, f, v);
    return st;
}

static int32_t r_equivalent_permeability(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"along", "across"};
    (void)s;
    size_t n, m;
    const double* t = vec(in[0], "thickness", &n);
    const double* k = vec(in[1], "k", &m);
    same_len(n, m, "k");
    rm_geotech_equivalent_permeability_result r;
    int32_t st = rm_geotech_equivalent_permeability(t, k, n, &r, d);
    double v[] = {r.along, r.across};
    *out = st ? 0 : record(2, f, v);
    return st;
}

static int32_t pressure_coefficients(int32_t st, const rm_geotech_earth_pressure_coefficients* r, mxArray** out) {
    static const char* const f[] = {"ka", "kp"};
    double v[] = {r->ka, r->kp};
    *out = st ? 0 : record(2, f, v);
    return st;
}

static int32_t r_rankine_coefficients(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    (void)s;
    rm_geotech_earth_pressure_coefficients r;
    int32_t st = rm_geotech_rankine_coefficients(scal(in[0], "phi"), scal(in[1], "beta"), &r, d);
    return pressure_coefficients(st, &r, out);
}

static int32_t r_coulomb_coefficients(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    (void)s;
    rm_geotech_earth_pressure_coefficients r;
    int32_t st = rm_geotech_coulomb_coefficients(scal(in[0], "phi"), scal(in[1], "delta"), scal(in[2], "beta"),
                                                 scal(in[3], "theta"), &r, d);
    return pressure_coefficients(st, &r, out);
}

/* An arm that the library does not define is NaN. */
static int32_t r_rankine_lateral_force(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"top_pressure", "bottom_pressure", "force_kept", "arm_kept", "force_cut", "arm_cut"};
    (void)s;
    rm_geotech_lateral_force r;
    int32_t st = rm_geotech_rankine_lateral_force(scal(in[0], "k"), scal(in[1], "gamma"), scal(in[2], "h"),
                                                  scal(in[3], "c"), scal(in[4], "surcharge"), whole(in[5], "active"), &r, d);
    double v[] = {r.top_pressure, r.bottom_pressure, r.force_kept, r.has_arm_kept ? r.arm_kept : NAN, r.force_cut,
                  r.has_arm_cut ? r.arm_cut : NAN};
    *out = st ? 0 : record(6, f, v);
    return st;
}

static int32_t r_retaining_wall_stability(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"vertical", "horizontal", "resisting_moment", "overturning_moment", "overturning",
                                    "sliding", "eccentricity", "q_max", "q_min"};
    static const char* const names[4] = {"vertical", "horizontal", "arm_x", "arm_y"};
    (void)s;
    const double* col[4];
    size_t len[4];
    for (int i = 0; i < 4; i++) {
        col[i] = vec(in[i], names[i], &len[i]);
        same_len(len[0], len[i], names[i]);
    }
    rm_geotech_wall_force* w = mxCalloc(len[0] + 1, sizeof(rm_geotech_wall_force));
    for (size_t k = 0; k < len[0]; k++) {
        w[k].vertical = col[0][k];
        w[k].horizontal = col[1][k];
        w[k].arm_x = col[2][k];
        w[k].arm_y = col[3][k];
    }
    rm_geotech_wall_stability r;
    int32_t st = rm_geotech_retaining_wall_stability(w, len[0], scal(in[4], "b"), scal(in[5], "base_friction"),
                                                     scal(in[6], "adhesion"), scal(in[7], "passive"), &r, d);
    double v[] = {r.vertical, r.horizontal, r.resisting_moment, r.overturning_moment, r.overturning, r.sliding,
                  r.eccentricity, r.q_max, r.q_min};
    *out = st ? 0 : record(9, f, v);
    return st;
}

/* in[7] is the key of a calibration set of Table 5-2 (a text), or empty for the settings of the caller. */
static int32_t r_terzaghi_bearing_capacity(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    rm_geotech_bearing r;
    double c = scal(in[0], "c"), q = scal(in[1], "q"), g = scal(in[2], "gamma"), b = scal(in[3], "b"), phi = scal(in[4], "phi");
    int32_t shape = whole(in[5], "shape"), local = whole(in[6], "local_shear");
    int32_t st;
    if (mxIsChar(in[7]) && mxGetNumberOfElements(in[7]) > 0) {
        char* key = text_of(in[7], "calibration");
        st = rm_geotech_terzaghi_bearing_capacity_table(s, key, strlen(key), c, q, g, b, phi, shape, local, &r, d);
    } else {
        st = rm_geotech_terzaghi_bearing_capacity_with(s, c, q, g, b, phi, shape, local, &r, d);
    }
    *out = st ? 0 : bearing_record(&r);
    return st;
}

static int32_t r_meyerhof_bearing_capacity(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const a[] = {"c", "q", "gamma", "b", "l", "df", "phi", "theta"};
    double x[8];
    (void)s;
    for (int i = 0; i < 8; i++) x[i] = scal(in[i], a[i]);
    rm_geotech_bearing r;
    int32_t st = rm_geotech_meyerhof_bearing_capacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], &r, d);
    *out = st ? 0 : bearing_record(&r);
    return st;
}

static int32_t r_hansen_bearing_capacity(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const a[] = {"c", "q", "gamma", "b", "l", "df", "phi", "v", "h", "ca", "eta", "beta"};
    double x[12];
    (void)s;
    for (int i = 0; i < 12; i++) x[i] = scal(in[i], a[i]);
    rm_geotech_bearing r;
    int32_t st = rm_geotech_hansen_bearing_capacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], x[11], &r, d);
    *out = st ? 0 : bearing_record(&r);
    return st;
}

static int32_t r_general_bearing_capacity(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const a[] = {"c", "q", "gamma", "b", "nc", "nq", "ng", "pc", "pq", "pg"};
    double x[10];
    (void)s;
    for (int i = 0; i < 10; i++) x[i] = scal(in[i], a[i]);
    rm_geotech_bearing r;
    int32_t st = rm_geotech_general_bearing_capacity(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], &r, d);
    *out = st ? 0 : bearing_record(&r);
    return st;
}

static int32_t r_groundwater_bearing_correction(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"surcharge", "weight"};
    rm_geotech_groundwater_correction r;
    int32_t st = rm_geotech_groundwater_bearing_correction_with(s, scal(in[0], "gamma"), scal(in[1], "gamma_sat"),
                                                                scal(in[2], "df"), scal(in[3], "b"), scal(in[4], "dw"), &r, d);
    double v[] = {r.surcharge, r.weight};
    *out = st ? 0 : record(2, f, v);
    return st;
}

static int32_t r_effective_footing(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"b", "l"};
    (void)s;
    rm_geotech_effective_footing_result r;
    int32_t st = rm_geotech_effective_footing(scal(in[0], "b"), scal(in[1], "l"), scal(in[2], "e_b"), scal(in[3], "e_l"), &r, d);
    double v[] = {r.b, r.l};
    *out = st ? 0 : record(2, f, v);
    return st;
}

static int32_t r_fellenius_slices(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    size_t n;
    double r = 0;
    (void)s;
    rm_geotech_slice* sl = slices_of(in, &n);
    int32_t st = rm_geotech_fellenius_slices(sl, n, &r, d);
    *out = st ? 0 : mxCreateDoubleScalar(r);
    return st;
}

static int32_t r_bishop_simplified_slices(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"factor", "iterations", "converged", "low_m_a"};
    size_t n;
    (void)s;
    rm_geotech_slice* sl = slices_of(in, &n);
    double it = scal(in[6], "max_iterations");
    if (!(it >= 0 && it == floor(it) && it <= 4294967295.0)) {
        fail_arg("out_of_range", "max_iterations", "a whole number of 0 or more is needed");
    }
    rm_geotech_bishop_outcome r;
    int32_t st = rm_geotech_bishop_simplified_slices(sl, n, (uint32_t)it, scal(in[7], "tolerance"), &r, d);
    double v[] = {r.factor, (double)r.iterations, (double)r.converged, (double)r.low_m_a};
    *out = st ? 0 : record(4, f, v);
    return st;
}

/* The result has one column vector for each field of the slice. */
static int32_t r_circle_slices(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    static const char* const f[] = {"weight", "width", "alpha", "u", "c", "phi"};
    static const char* const a[] = {"height", "beta", "xc", "yc", "radius", "x_left", "x_right", "gamma", "c", "phi", "ru"};
    double x[11];
    (void)s;
    for (int i = 0; i < 11; i++) x[i] = scal(in[i], a[i]);
    double nd = scal(in[11], "n");
    if (!(nd >= 0 && nd == floor(nd) && nd <= 1e6)) {
        fail_arg("out_of_range", "n", "a whole number of slices is needed");
    }
    size_t n = (size_t)nd;
    rm_geotech_slice* sl = mxCalloc(n + 1, sizeof(rm_geotech_slice));
    int32_t st = rm_geotech_circle_slices(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8], x[9], x[10], sl, n, d);
    if (st) {
        *out = 0;
        return st;
    }
    mxArray* r = mxCreateStructMatrix(1, 1, 6, (const char**)f);
    for (int i = 0; i < 6; i++) {
        mxArray* col = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
        for (size_t k = 0; k < n; k++) {
            const double p[6] = {sl[k].weight, sl[k].width, sl[k].alpha, sl[k].u, sl[k].c, sl[k].phi};
            mxGetPr(col)[k] = p[i];
        }
        mxSetFieldByNumber(r, 0, i, col);
    }
    *out = r;
    return 0;
}

static int32_t r_pile_total_capacity(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    size_t n;
    double r = 0;
    (void)s;
    const double* side = vec(in[0], "side", &n);
    int32_t st = rm_geotech_pile_total_capacity(side, n, scal(in[1], "tip"), &r, d);
    *out = st ? 0 : mxCreateDoubleScalar(r);
    return st;
}

static int32_t r_magnitude_scaling_factor_set(const void* s, const mxArray** in, mxArray** out, rm_geotech_detail* d) {
    double r = 0;
    (void)s;
    char* key = text_of(in[1], "calibration");
    int32_t st = rm_geotech_magnitude_scaling_factor_set(scal(in[0], "m"), key, strlen(key), &r, d);
    *out = st ? 0 : mxCreateDoubleScalar(r);
    return st;
}
