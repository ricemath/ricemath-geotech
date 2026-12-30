step "Languages: functions of each language compared with the C header, C names, C page"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
for lib in target/release/libricemath_geotech_capi.so target/release/libricemath_geotech_capi.dylib; do
    if [ -f "$lib" ]; then python3 -I tools/check_language_functions.py --exports "$lib"; break; fi
done
python3 -I tools/check_c_page.py target/release/libricemath_geotech_capi.a
