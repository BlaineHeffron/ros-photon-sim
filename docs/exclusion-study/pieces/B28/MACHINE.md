# B28, phase B
- branch: claude/ros-photon-sim-exclusion-study-session-b-mj9etj
- commit: 43e5a951459a6cda4314e0b7aad0d9d2e7b44829
- instance type: not known
- CPU:  Intel(R) Xeon(R) Processor @ 2.10GHz
- cores: 4
- flags:  fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ss ht syscall nx pdpe1gb rdtscp lm constant_tsc rep_good nopl xtopology nonstop_tsc cpuid tsc_known_freq pni pclmulqdq ssse3 fma cx16 pcid sse4_1 sse4_2 x2apic movbe popcnt tsc_deadline_timer aes xsave avx f16c rdrand hypervisor lahf_lm abm 3dnowprefetch cpuid_fault ssbd ibrs ibpb stibp ibrs_enhanced fsgsbase tsc_adjust bmi1 hle avx2 smep bmi2 erms invpcid rtm avx512f avx512dq rdseed adx smap avx512ifma clflushopt clwb avx512cd sha_ni avx512bw avx512vl xsaveopt xsavec xgetbv1 xsaves avx_vnni avx512_bf16 wbnoinvd arat avx512vbmi umip avx512_vbmi2 gfni vaes vpclmulqdq avx512_vnni avx512_bitalg avx512_vpopcntdq rdpid cldemote movdiri movdir64b fsrm md_clear serialize tsxldtrk amx_bf16 avx512_fp16 amx_tile amx_int8 arch_capabilities
- kernel: 6.18.44-fc-v1478
- rustc 1.97.0 (2d8144b78 2026-07-07)
- glibc: ldd (Ubuntu GLIBC 2.39-0ubuntu8.12) 2.39
- git diff --stat a43ac31 HEAD:
     docs/exclusion-study/PLAN.md | 359 +++++++++++++++++++++++++++++++++++++++++++
     1 file changed, 359 insertions(+)
- `test "$(git rev-parse HEAD)" = 43e5a951459a6cda4314e0b7aad0d9d2e7b44829`: start 2026-12-09T23:12:07Z, end 2026-12-09T23:12:07Z, exit 0
- `test "$(git diff --name-only a43ac31 HEAD)" = docs/exclusion-study/PLAN.md`: start 2026-12-09T23:12:07Z, end 2026-12-09T23:12:07Z, exit 0
- `cargo test`: start 2026-12-09T23:12:10Z, end 2026-12-09T23:15:12Z, exit 0
- `cargo build --release --locked`: start 2026-12-09T23:15:12Z, end 2026-12-09T23:15:26Z, exit 0
- binary SHA-256: c92e5fd077e1b4975d4dc4e962f5b9b8d3b55fe74282780aa0f277d7593838e1
- `grep -qw fma /proc/cpuinfo && grep -qw avx2 /proc/cpuinfo`: start 2026-12-09T23:15:41Z, end 2026-12-09T23:15:41Z, exit 0
- `./target/release/ros-photon-sim study probe D1 | cmp - docs/exclusion-study/search/probe-D1.tsv`: start 2026-12-09T23:15:41Z, end 2026-12-09T23:15:57Z, exit 0
- `./target/release/ros-photon-sim study probe U9 | cmp - docs/exclusion-study/search/probe-U9.tsv`: start 2026-12-09T23:15:57Z, end 2026-12-09T23:16:13Z, exit 0
- `./target/release/ros-photon-sim study base D1-0 2>/dev/null | cmp - <(git show 28db08c:docs/exclusion-study/out/base-D1-0.tsv)`: start 2026-12-09T23:16:13Z, end 2026-12-09T23:22:48Z, exit 0
- `./target/release/ros-photon-sim study base D1-b 2>/dev/null | cmp - <(git show 28db08c:docs/exclusion-study/out/base-D1-b.tsv)`: start 2026-12-09T23:22:48Z, end 2026-12-09T23:29:51Z, exit 0
- `test "$(./target/release/ros-photon-sim study run D1-0 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 5cf81baf796106177999b5d83dcecd89ad055ef9a1395448a3023fad3ac125ad`: start 2026-12-09T23:29:51Z, end 2026-12-09T23:30:13Z, exit 0
- `test "$(./target/release/ros-photon-sim study run D1-b 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 3c7f66e8ba7dcf257baf072333e71c268b06e8ac7811d657a7167e3f3a80af4a`: start 2026-12-09T23:30:13Z, end 2026-12-09T23:30:37Z, exit 0
- `test "$(./target/release/ros-photon-sim study run U9-0 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = c5debf58417f5a8bdc3df7956e0cbeb3a0d8fc0bf58485fc809eac1ea3d163aa`: start 2026-12-09T23:30:37Z, end 2026-12-09T23:30:59Z, exit 0
- `test "$(./target/release/ros-photon-sim study run U9-b 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 9bb57c01721432d1471487a92305a3a255128661bd1bfc99f0c8dc068893e060`: start 2026-12-09T23:30:59Z, end 2026-12-09T23:31:19Z, exit 0
- `test "$(./target/release/ros-photon-sim study run U20-b 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 85b3253cb0622f36f205019bdecd2579f4474e64a6010b897ed76033519df1f6`: start 2026-12-09T23:31:19Z, end 2026-12-09T23:31:39Z, exit 0
- `test "$(./target/release/ros-photon-sim study run M5-0 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 8c9a36e80d72f66a57e2e144bf4dac60d6ce083225ed1843a6f3c8529ce0dbca`: start 2026-12-09T23:31:40Z, end 2026-12-09T23:32:08Z, exit 0
- `test "$(./target/release/ros-photon-sim study run M5-b 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 994530648c0646c481cd2bd49737ed73fbb36c0c44151cc442356de8e42e76a5`: start 2026-12-09T23:32:08Z, end 2026-12-09T23:32:35Z, exit 0
- `test "$(./target/release/ros-photon-sim study run Q9 100 102 2>/dev/null | sha256sum | cut -d' ' -f1)" = 74390ada1919f6f5190e8fb293530b4807e0cc0c66cde2ff3082f9b02df95332`: start 2026-12-09T23:32:35Z, end 2026-12-09T23:32:49Z, exit 0
check of the machine: passed
- `./target/release/ros-photon-sim study run U24-0 > docs/exclusion-study/pieces/B28/run-U24-0.tsv 2> docs/exclusion-study/pieces/B28/run-U24-0.stderr`: start 2026-12-09T23:32:53Z, end 2026-12-10T00:18:36Z, exit 0
- `./target/release/ros-photon-sim study run Q26 > docs/exclusion-study/pieces/B28/run-Q26.tsv 2> docs/exclusion-study/pieces/B28/run-Q26.stderr`: start 2026-12-10T00:18:40Z, end 2026-12-10T00:52:27Z, exit 0
- `./target/release/ros-photon-sim study run U25-0 0 10 > docs/exclusion-study/pieces/B28/rerun-U25-0.tsv 2> /dev/null`: start 2026-12-10T00:52:31Z, end 2026-12-10T00:54:10Z, exit 0
- `./target/release/ros-photon-sim study run Q27 0 10 > docs/exclusion-study/pieces/B28/rerun-Q27.tsv 2> /dev/null`: start 2026-12-10T00:54:13Z, end 2026-12-10T00:56:05Z, exit 0
