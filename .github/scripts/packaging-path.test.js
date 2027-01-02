// SPDX-License-Identifier: GPL-3.0-only
// The way of a package from build to release, with the scripts as the workflow calls them: build-program.sh, the pack, the
// smoke test with install.sh, the join of the two macOS halves and the upload. Made-up programs stand where cargo, rustc,
// pnpm, lipo and gh would be, so nothing is compiled and nothing leaves the machine.
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');

const skip = process.platform === 'linux' ? false : 'the made-up run stands for a Linux runner';

/** Writes a file and the folders above it; a text that starts with `#!` can be run. */
function write(file, text) {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text, { mode: text.startsWith('#!') ? 0o755 : 0o644 });
}

/** A repository with the packaging files of this one, and the made-up tools beside it. */
function madeUp() {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'packaging path '));
  const root = path.join(dir, 'repository');
  for (const folder of ['packaging', 'scripts']) {
    fs.cpSync(path.join(__dirname, '..', folder), path.join(root, '.github', folder), { recursive: true });
  }
  write(path.join(root, 'LICENSE'), 'GNU GENERAL PUBLIC LICENSE\n');
  write(path.join(root, 'LEGAL.md'), 'Playing needs a purchased copy.\n');
  fs.mkdirSync(path.join(root, 'apps', 'raul-desktop'), { recursive: true });
  fs.mkdirSync(path.join(root, 'apps', 'raul-ui'), { recursive: true });

  const crate = path.join(dir, 'registry', 'made-up-1.0.0');
  write(path.join(crate, 'LICENSE'), 'a made-up crate licence\n');
  write(path.join(dir, 'metadata.json'), JSON.stringify({
    packages: [{
      id: 'made-up', name: 'made-up', version: '1.0.0', license: 'MIT', source: 'registry+made-up',
      manifest_path: path.join(crate, 'Cargo.toml'),
    }, ...['raul', 'raul-desktop', 'nvengine'].map((name) => ({ id: name, name, source: null }))],
    resolve: {
      root: null,
      nodes: ['raul', 'raul-desktop', 'nvengine'].map((id) => ({ id, deps: [{ pkg: 'made-up' }] })).concat({ id: 'made-up', deps: [] }),
    },
  }));
  const npm = path.join(dir, 'registry', 'vue');
  write(path.join(npm, 'LICENSE'), 'a made-up npm licence\n');
  write(path.join(npm, 'package.json'), JSON.stringify({ license: 'MIT' }));
  write(path.join(dir, 'packages.json'), JSON.stringify([{ name: 'vue', version: '3.0.0', path: npm }]));

  const tools = path.join(dir, 'tools');
  // `cargo build` leaves a program that says its version where cargo would; `cargo metadata` prints a made-up document.
  write(path.join(tools, 'cargo'), `#!/bin/sh
set -eu
if [ "$1" = metadata ]; then cat "${dir}/metadata.json"; exit 0; fi
name=raul-desktop; target=.; into=target
while [ "$#" -gt 0 ]; do
    case "$1" in
        -p) name="$2" ;;
        --manifest-path) into=engine/target ;;
        --target) target="$2" ;;
    esac
    shift
done
mkdir -p "$into/$target/release"
# As the real programs: one built without RAUL_RELEASE_BUILD says it is a development build.
label=0.1.0
[ -n "\${RAUL_RELEASE_BUILD:-}" ] || label='0.1.0 (local development build)'
# As the real raul, whose --version is the plain number whatever the build.
plain="$label"; [ "$name" != raul ] || plain=0.1.0
printf '#!/bin/sh\\ncase "$1" in describe) echo %s ;; --version) echo "%s %s" ;; *) echo "%s %s" ;; esac\\n' \\
    "'{\\"engine_version\\": \\"0.1.0\\"}'" "$name" "$plain" "$name" "$label" > "$into/$target/release/$name"
chmod 0755 "$into/$target/release/$name"
`);
  write(path.join(tools, 'rustc'), '#!/bin/sh\necho "host: x86_64-unknown-linux-gnu"\n');
  write(path.join(tools, 'pnpm'), `#!/bin/sh
set -eu
[ "$1" = build:desktop ] || exit 0
mkdir -p dist && cp "${dir}/packages.json" dist/desktop-packages.json
`);
  // lipo refuses what is no program.
  write(path.join(tools, 'lipo'), `#!/bin/sh
set -eu
if [ "$1" = -archs ]; then echo "\${LIPO_ARCHS:-x86_64 arm64}"; exit 0; fi
out="$3"; shift 3
for input in "$@"; do
    [ "$(head -c 2 "$input")" = '#!' ] || { echo "can't figure out the architecture type of: $input" >&2; exit 1; }
done
cp "$1" "$out"
`);
  const env = { ...process.env, PATH: `${tools}${path.delimiter}${process.env.PATH}`, GITHUB_WORKSPACE: root, SOURCE_DATE_EPOCH: '1700000000' };
  delete env.RAUL_RELEASE_BUILD;
  const run = (script, ...args) => execFileSync(path.join(root, '.github', script), args, { cwd: root, env, stdio: 'pipe' });
  return { dir, root, env, run, tools };
}

for (const [product, programs] of [['raul', ['raul', 'raul-desktop']], ['nvengine', ['nvengine']]]) {
  test(`the package of ${product} is built, packed, tried and installed on Linux`, { skip }, () => {
    const { dir, run } = madeUp();
    try {
      const bin = path.join(dir, 'bin');
      const packages = path.join(dir, 'packages');
      run('packaging/build-program.sh', product, 'host', bin);
      assert.deepEqual(fs.readdirSync(bin).sort(), ['lists', ...programs].sort(), 'programs and the lists, nothing else');
      run('scripts/packaging-pack.sh', product, '0.1.0', 'linux', 'x86_64', 'tar.gz', bin, packages);
      // Unpacks the archive, runs its programs, runs install.sh into a prefix and runs what it installed.
      run('scripts/packaging-smoke.sh', product, '0.1.0', 'linux', 'x86_64', packages);
      const notices = fs.readFileSync(path.join(packages, `${product}-0.1.0-linux-x86_64`, 'THIRD-PARTY.txt'), 'utf8');
      assert.match(notices, /a made-up crate licence/);
      assert.equal(notices.includes('a made-up npm licence'), product === 'raul');
      // What the publish job downloads: the archive and the list, and nothing else.
      const dist = path.join(dir, 'dist');
      for (const name of [`${product}-0.1.0-linux-x86_64.tar.gz`, 'SHA256SUMS-linux']) {
        fs.cpSync(path.join(packages, name), path.join(dist, name));
      }
      run('scripts/packaging-publish-verify.sh', 'linux', dist);
      write(path.join(dist, `${product}-0.1.0-linux`), 'a file that no list names\n');
      assert.throws(() => run('scripts/packaging-publish-verify.sh', 'linux', dist), /not in the checksum list/);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });

  test(`the two macOS halves of ${product} are joined and packed where nothing was built`, { skip }, () => {
    const { dir, env, run } = madeUp();
    try {
      const halves = path.join(dir, 'halves');
      for (const target of ['aarch64-apple-darwin', 'x86_64-apple-darwin']) {
        run('packaging/build-program.sh', product, target, path.join(halves, `macos-half-${product}-${target}`));
      }
      // The job that joins them has no cargo registry and no node_modules.
      fs.rmSync(path.join(dir, 'registry'), { recursive: true });
      const bin = path.join(dir, 'bin');
      const packages = path.join(dir, 'packages');
      // lipo names the processors in either order; a program with one of them alone is refused.
      for (const archs of ['arm64 x86_64', 'x86_64 arm64']) {
        env.LIPO_ARCHS = archs;
        run('scripts/packaging-lipo.sh', product, halves, bin);
        fs.rmSync(bin, { recursive: true });
      }
      env.LIPO_ARCHS = 'arm64';
      assert.throws(() => run('scripts/packaging-lipo.sh', product, halves, bin), /is not universal/);
      fs.rmSync(bin, { recursive: true });
      delete env.LIPO_ARCHS;
      run('scripts/packaging-lipo.sh', product, halves, bin);
      run('scripts/packaging-pack.sh', product, '0.1.0', 'macos', 'universal', 'tar.gz', bin, packages);
      const folder = path.join(packages, `${product}-0.1.0-macos-universal`);
      for (const program of programs) assert.ok(fs.existsSync(path.join(folder, program)), program);
      assert.match(fs.readFileSync(path.join(folder, 'THIRD-PARTY.txt'), 'utf8'), /a made-up crate licence/);
    } finally {
      fs.rmSync(dir, { recursive: true, force: true });
    }
  });
}

test('the smoke test of a release refuses a development build', { skip }, () => {
  const { dir, env, run } = madeUp();
  try {
    const bin = path.join(dir, 'bin');
    const packages = path.join(dir, 'packages');
    const smoke = () => run('scripts/packaging-smoke.sh', 'raul', '0.1.0', 'linux', 'x86_64', packages);
    const build = () => {
      run('packaging/build-program.sh', 'raul', 'host', bin);
      run('scripts/packaging-pack.sh', 'raul', '0.1.0', 'linux', 'x86_64', 'tar.gz', bin, packages);
    };
    build();
    env.RAUL_RELEASE_BUILD = '1';
    // Both programs are caught, each by what it prints.
    assert.throws(smoke, (error) => /raul version says the version: a release, but/.test(String(error.stdout)) && /raul-desktop --version says the version: a release, but/.test(String(error.stdout)));
    build();
    smoke();
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('every job that builds the programs marks a release build first', () => {
  const workflow = fs.readFileSync(path.join(__dirname, '..', 'workflows', 'packages.yml'), 'utf8');
  const building = workflow.split(/\n(?=  [a-z-]+:\n)/).filter((job) => job.includes('build-program.sh'));
  assert.equal(building.length, 3, 'Linux, each macOS processor, Windows');
  for (const job of building) {
    const version = job.indexOf('packaging-version.sh');
    assert.ok(version > 0 && version < job.indexOf('build-program.sh'), job.split('\n')[0]);
  }
});

test('only an asset that is uploaded whole counts as there', { skip }, () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'packaging upload '));
  try {
    write(path.join(dir, 'dist', 'raul.tar.gz'), 'the package\n');
    write(path.join(dir, 'dist', 'SHA256SUMS-linux'), 'the list\n');
    write(path.join(dir, 'gh'), `#!/bin/sh
if [ "$2" = view ]; then cat "${dir}/assets"; exit 0; fi
shift 3
echo "$*" >> "${dir}/uploads"
`);
    const upload = (assets) => {
      write(path.join(dir, 'assets'), assets);
      fs.rmSync(path.join(dir, 'uploads'), { force: true });
      execFileSync(path.join(__dirname, 'packaging-upload.sh'), ['raul-v0.1.0', 'linux', path.join(dir, 'dist')], {
        env: { ...process.env, PATH: `${dir}${path.delimiter}${process.env.PATH}`, REPO: 'made/up' },
        stdio: 'pipe',
      });
      const log = path.join(dir, 'uploads');
      return fs.existsSync(log) ? fs.readFileSync(log, 'utf8').trim().split('\n').map((line) => line.split(' ')[0]) : [];
    };
    assert.deepEqual(upload('SHA256SUMS-linux\tuploaded\t9\n'), [], 'the system is complete');
    for (const cutOff of ['', 'SHA256SUMS-linux\tstarter\t0\n', 'SHA256SUMS-linux\tstarter\t9\n', 'SHA256SUMS-linux\tuploaded\t4\n']) {
      assert.deepEqual(upload(cutOff), ['raul.tar.gz', 'SHA256SUMS-linux'], `the list goes last after ${JSON.stringify(cutOff)}`);
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

/** The text of one job of the workflow. */
function job(name) {
  const workflow = fs.readFileSync(path.join(__dirname, '..', 'workflows', 'packages.yml'), 'utf8');
  const found = workflow.split(/\n(?=  [a-z-]+:\n)/).find((each) => each.startsWith(`  ${name}:\n`));
  assert.ok(found, name);
  return found;
}

/** The commands of the one-line `run:` steps of a job, in order. */
const commands = (name) => [...job(name).matchAll(/^ +(?:- )?run: (?!\|)(.+)$/gm)].map((match) => match[1]);

/** The PATH `programs` without the program `without`: a folder that holds it is replaced by links to all its others. */
function withoutProgram(dir, programs, without) {
  return programs.split(path.delimiter).map((from, at) => {
    if (!fs.existsSync(path.join(from, without))) return from;
    const folder = path.join(dir, `without-${without}-${at}`);
    fs.mkdirSync(folder);
    for (const name of fs.readdirSync(from)) {
      if (name !== without) fs.symlinkSync(path.join(from, name), path.join(folder, name));
    }
    return folder;
  }).join(path.delimiter);
}

test('the three publish jobs run from the first step to the last on what the build jobs leave', { skip }, () => {
  const { dir, root, env, run, tools } = madeUp();
  try {
    // The release, as a made-up gh keeps it: one line for each asset.
    const release = path.join(dir, 'release');
    write(release, '');
    write(path.join(tools, 'gh'), `#!/bin/sh
set -eu
[ "$1 $3" = "release raul-v0.1.0" ] || { echo "unexpected: $*" >&2; exit 1; }
if [ "$2" = view ]; then cat "${release}"; exit 0; fi
shift 3
while [ "$#" -gt 0 ]; do
    case "$1" in
        --repo) shift ;;
        --clobber) ;;
        *)
            grep -v "^$1	" "${release}" > "${release}.new" || true
            printf '%s\\tuploaded\\t%s\\n' "$1" "$(wc -c < "$1" | tr -d ' ')" >> "${release}.new"
            mv "${release}.new" "${release}" ;;
    esac
    shift
done
`);
    const bin = path.join(dir, 'bin');
    const halves = path.join(dir, 'halves');
    const temp = (system) => path.join(dir, `runner-${system}`);
    const packages = (system) => path.join(temp(system), 'packages');

    // What each build job leaves in its packages folder.
    run('packaging/build-program.sh', 'raul', 'host', bin);
    run('scripts/packaging-pack.sh', 'raul', '0.1.0', 'linux', 'x86_64', 'tar.gz', bin, packages('linux'));
    run('scripts/packaging-smoke.sh', 'raul', '0.1.0', 'linux', 'x86_64', packages('linux'));
    // The macOS side runs as on a runner that has no sha256sum.
    const everywhere = env.PATH;
    const macos = withoutProgram(dir, everywhere, 'sha256sum');
    env.PATH = macos;
    assert.throws(() => execFileSync('sh', ['-c', 'command -v sha256sum'], { env, stdio: 'pipe' }));
    for (const target of ['aarch64-apple-darwin', 'x86_64-apple-darwin']) {
      run('packaging/build-program.sh', 'raul', target, path.join(halves, `macos-half-raul-${target}`));
    }
    run('scripts/packaging-lipo.sh', 'raul', halves, path.join(dir, 'joined'));
    run('scripts/packaging-pack.sh', 'raul', '0.1.0', 'macos', 'universal', 'tar.gz', path.join(dir, 'joined'), packages('macos'));
    run('scripts/packaging-smoke.sh', 'raul', '0.1.0', 'macos', 'universal', packages('macos'));
    env.PATH = everywhere;
    // Windows: the zip from the same packer, a made-up installer, and the list as install-test.ps1 writes it.
    const windows = path.join(dir, 'windows');
    for (const name of ['raul', 'raul-desktop']) fs.cpSync(path.join(bin, name), path.join(windows, `${name}.exe`));
    fs.cpSync(path.join(bin, 'lists'), path.join(windows, 'lists'), { recursive: true });
    run('scripts/packaging-pack.sh', 'raul', '0.1.0', 'windows', 'x86_64', 'zip', windows, packages('windows'));
    const base = 'raul-0.1.0-windows-x86_64';
    write(path.join(packages('windows'), `${base}.exe`), 'a made-up installer\n');
    const script = fs.readFileSync(path.join(root, '.github', 'packaging', 'windows', 'install-test.ps1'), 'utf8');
    assert.match(script, /packaging-sums\.js" SHA256SUMS-windows "\$base\.zip" "\$base\.exe"/);
    execFileSync('node', [path.join(root, '.github', 'scripts', 'packaging-sums.js'), 'SHA256SUMS-windows', `${base}.zip`, `${base}.exe`], { cwd: packages('windows') });

    const publish = (system) => {
      // actions/download-artifact with merge-multiple: the files that the build job named, side by side.
      const named = [...job(`build-${system}`).matchAll(/\$\{\{ runner\.temp \}\}\/packages\/(\S+)/g)].map((match) => match[1]);
      const checkout = path.join(dir, `checkout-${system}`);
      fs.rmSync(checkout, { recursive: true, force: true });
      fs.cpSync(path.join(root, '.github'), path.join(checkout, '.github'), { recursive: true });
      for (const file of fs.readdirSync(packages(system))) {
        const wanted = named.some((glob) => (glob.startsWith('*') ? file.endsWith(glob.slice(1)) : file === glob));
        if (wanted) fs.cpSync(path.join(packages(system), file), path.join(checkout, 'dist', file));
      }
      assert.match(job(`publish-${system}`), new RegExp(`pattern: packages-\\*-${system}\\n +path: dist\\n +merge-multiple: true`));
      assert.match(job(`publish-${system}`), /subject-path: dist\/\*/);
      const steps = commands(`publish-${system}`);
      assert.equal(steps.length, 2, 'verify, then upload');
      for (const step of steps) {
        execFileSync('bash', ['-euo', 'pipefail', '-c', step], {
          cwd: checkout, stdio: 'pipe', env: { ...env, TAG: 'raul-v0.1.0', REPO: 'made/up', GH_TOKEN: 'none' },
        });
      }
    };

    for (const system of ['linux', 'macos', 'windows']) {
      // The build job checks the same files with the same script.
      const check = commands(`build-${system}`).find((step) => step.includes('packaging-check-upload.sh'));
      const programs = system === 'macos' ? macos : everywhere;
      execFileSync('bash', ['-c', check], { cwd: root, stdio: 'pipe', env: { ...env, PATH: programs, RUNNER_TEMP: temp(system) } });
      publish(system);
    }
    const assets = () => fs.readFileSync(release, 'utf8').trim().split('\n').map((line) => line.split('\t')[0]);
    assert.deepEqual(assets().sort(), [
      'SHA256SUMS-linux', 'SHA256SUMS-macos', 'SHA256SUMS-windows', 'raul-0.1.0-linux-x86_64.tar.gz',
      'raul-0.1.0-macos-universal.tar.gz', `${base}.exe`, `${base}.zip`,
    ]);
    // Started again, every job finds its system complete and changes nothing.
    const before = fs.readFileSync(release, 'utf8');
    for (const system of ['linux', 'macos', 'windows']) publish(system);
    assert.equal(fs.readFileSync(release, 'utf8'), before);

    // A list with carriage returns, as Windows PowerShell writes it, stops in the build job already.
    const list = path.join(packages('windows'), 'SHA256SUMS-windows');
    fs.writeFileSync(list, fs.readFileSync(list, 'utf8').replaceAll('\n', '\r\n'));
    assert.throws(() => run('scripts/packaging-check-upload.sh', 'windows', packages('windows')), /carriage returns/);

    // What else the check refuses.
    const linux = packages('linux');
    const good = fs.readFileSync(path.join(linux, 'SHA256SUMS-linux'), 'utf8');
    const refused = (text, why) => {
      fs.writeFileSync(path.join(linux, 'SHA256SUMS-linux'), text);
      assert.throws(() => run('scripts/packaging-check-upload.sh', 'linux', linux), why);
    };
    refused(`${good}not a line\n`, /cannot be read/);
    refused(good + good, /twice/);
    refused(good.trimEnd(), /cut off/);
    refused(`${good}${'0'.repeat(64)}  gone.tar.gz\n`, /is no file here/);
    refused(good.replace(/^./, (digit) => (digit === '0' ? '1' : '0')), /does not match/);
    write(path.join(linux, 'extra'), 'one too many\n');
    refused(good, /extra is not in the checksum list/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('the zip has forward slashes, unpacks to the same files, and needs the time of a commit', { skip }, () => {
  const { archive } = require('./packaging-pack.js');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'packaging zip '));
  const epoch = process.env.SOURCE_DATE_EPOCH;
  try {
    const folder = path.join(dir, 'raul-0.1.0-windows-x86_64');
    write(path.join(folder, 'NOTICES', 'one', 'notice.txt'), 'a notice\n'.repeat(100));
    write(path.join(folder, 'raul.exe'), 'a program\n');
    process.env.SOURCE_DATE_EPOCH = '1700000000';
    const target = archive(folder, 'zip', dir);
    // Python reads the names and the checksums of each file, as another reader of zips would.
    const read = 'import sys,zipfile; z=zipfile.ZipFile(sys.argv[1]); assert z.testzip() is None; print("\\n".join(z.namelist())); z.extractall(sys.argv[2])';
    const into = path.join(dir, 'unpacked');
    const names = execFileSync('python3', ['-I', '-c', read, target, into]).toString().trim().split('\n');
    assert.deepEqual(names, ['raul-0.1.0-windows-x86_64/NOTICES/one/notice.txt', 'raul-0.1.0-windows-x86_64/raul.exe']);
    assert.equal(fs.readFileSync(path.join(into, names[0]), 'utf8'), 'a notice\n'.repeat(100));
    process.env.SOURCE_DATE_EPOCH = 'no time';
    assert.throws(() => archive(folder, 'zip', dir), /no time of the commit/);
  } finally {
    if (epoch === undefined) delete process.env.SOURCE_DATE_EPOCH;
    else process.env.SOURCE_DATE_EPOCH = epoch;
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
