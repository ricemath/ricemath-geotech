// Focused runner; first build the gateway with sh matlab/build.sh target/matlab-gap-tests.
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';

for (const script of ['run_tests', 'readme_check']) {
    test(`MATLAB ${script}`, { timeout: 55000 }, () => {
        const output = execFileSync('octave-cli', [
            '--no-gui', `matlab/tests/${script}.m`, 'target/matlab-gap-tests',
        ], { encoding: 'utf8', timeout: 50000 });
        process.stdout.write(output);
    });
}
