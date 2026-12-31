step "Java: one jar with the native library, replay from the jar with no library setting"
python3 -I tools/check_java_version.py --self-test
python3 -I tools/check_java_version.py
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-geotech-capi
jar_dir="$(mktemp -d)"
case "$(uname -s)" in
    Linux) jar_os=linux; jar_file=libricemath_geotech_capi.so ;;
    Darwin) jar_os=macos; jar_file=libricemath_geotech_capi.dylib ;;
    *) jar_os=windows; jar_file=ricemath_geotech_capi.dll ;;
esac
case "$(uname -m)" in
    arm64|aarch64) jar_arch=aarch64 ;;
    *) jar_arch=x86_64 ;;
esac
mkdir -p "$jar_dir/classes" "$jar_dir/replay" "$jar_dir/run" "$jar_dir/classes/native/$jar_os-$jar_arch"
# shellcheck disable=SC2046
javac --release 22 -Xlint:all -Werror -d "$jar_dir/classes" $(find java/src java/generated -name '*.java')
cp "target/release/$jar_file" "$jar_dir/classes/native/$jar_os-$jar_arch/"
jar --create --file "$jar_dir/geotech.jar" -C "$jar_dir/classes" .
javac --release 22 -Xlint:all -Werror -cp "$jar_dir/geotech.jar" -d "$jar_dir/replay" java/tests/Check.java java/tests/ReplayTest.java
# The run folder has no target/ folder above it, so only the jar can give the library.
(cd "$jar_dir/run" && env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    java --enable-native-access=ALL-UNNAMED -Drepo.root="$OLDPWD" -cp "$jar_dir/geotech.jar:$jar_dir/replay" ReplayTest)
