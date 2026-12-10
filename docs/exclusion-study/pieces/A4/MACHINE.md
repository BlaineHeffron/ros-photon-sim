# A4, phase A
- branch: claude/ros-photon-sim-exclusion-study-session-a-zebyu4
- commit: 43e5a951459a6cda4314e0b7aad0d9d2e7b44829
- instance type: not known
- CPU:  Intel(R) Xeon(R) Processor @ 2.30GHz
- cores: 4
- flags:  fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ss ht syscall nx pdpe1gb rdtscp lm constant_tsc rep_good nopl xtopology nonstop_tsc cpuid tsc_known_freq pni pclmulqdq ssse3 fma cx16 pcid sse4_1 sse4_2 x2apic movbe popcnt tsc_deadline_timer aes xsave avx f16c rdrand hypervisor lahf_lm abm 3dnowprefetch cpuid_fault ssbd ibrs ibpb stibp ibrs_enhanced fsgsbase tsc_adjust bmi1 hle avx2 smep bmi2 erms invpcid rtm avx512f avx512dq rdseed adx smap avx512ifma clflushopt clwb avx512cd sha_ni avx512bw avx512vl xsaveopt xsavec xgetbv1 xsaves avx_vnni avx512_bf16 wbnoinvd arat avx512vbmi umip pku ospke avx512_vbmi2 gfni vaes vpclmulqdq avx512_vnni avx512_bitalg avx512_vpopcntdq rdpid bus_lock_detect cldemote movdiri movdir64b fsrm md_clear serialize tsxldtrk amx_bf16 avx512_fp16 amx_tile amx_int8 flush_l1d arch_capabilities
- kernel: 6.18.44-fc-v1422
- rustc 1.97.0 (2d8144b78 2026-07-07)
- glibc: ldd (Ubuntu GLIBC 2.39-0ubuntu8.12) 2.39
- git diff --stat a43ac31 HEAD:
     docs/exclusion-study/PLAN.md | 359 +++++++++++++++++++++++++++++++++++++++++++
     1 file changed, 359 insertions(+)
- `test "$(git rev-parse HEAD)" = 43e5a951459a6cda4314e0b7aad0d9d2e7b44829`: start 2026-12-09T15:52:05Z, end 2026-12-09T15:52:05Z, exit 0
- `test "$(git diff --name-only a43ac31 HEAD)" = docs/exclusion-study/PLAN.md`: start 2026-12-09T15:52:05Z, end 2026-12-09T15:52:05Z, exit 0
- `cargo test`: start 2026-12-09T15:52:09Z, end 2026-12-09T15:54:35Z, exit 0
- `cargo build --release --locked`: start 2026-12-09T15:54:35Z, end 2026-12-09T15:54:50Z, exit 0
- binary SHA-256: c92e5fd077e1b4975d4dc4e962f5b9b8d3b55fe74282780aa0f277d7593838e1
- `grep -qw fma /proc/cpuinfo && grep -qw avx2 /proc/cpuinfo`: start 2026-12-09T15:54:55Z, end 2026-12-09T15:54:56Z, exit 0
- `./target/release/ros-photon-sim study probe D1 | cmp - docs/exclusion-study/search/probe-D1.tsv`: start 2026-12-09T15:54:56Z, end 2026-12-09T15:55:09Z, exit 0
- `./target/release/ros-photon-sim study probe U9 | cmp - docs/exclusion-study/search/probe-U9.tsv`: start 2026-12-09T15:55:09Z, end 2026-12-09T15:55:23Z, exit 0
- `./target/release/ros-photon-sim study base D1-0 2>/dev/null | cmp - <(git show 28db08c:docs/exclusion-study/out/base-D1-0.tsv)`: start 2026-12-09T15:55:23Z, end 2026-12-09T16:00:22Z, exit 0
- `./target/release/ros-photon-sim study base D1-b 2>/dev/null | cmp - <(git show 28db08c:docs/exclusion-study/out/base-D1-b.tsv)`: start 2026-12-09T16:00:22Z, end 2026-12-09T16:05:19Z, exit 0
check of the machine: passed
- `./target/release/ros-photon-sim study base D3-b > docs/exclusion-study/pieces/A4/base-D3-b.tsv 2> docs/exclusion-study/pieces/A4/base-D3-b.stderr`: start 2026-12-09T16:05:24Z, end 2026-12-09T16:10:28Z, exit 0
- `./target/release/ros-photon-sim study base U13-b > docs/exclusion-study/pieces/A4/base-U13-b.tsv 2> docs/exclusion-study/pieces/A4/base-U13-b.stderr`: start 2026-12-09T16:10:28Z, end 2026-12-09T16:15:24Z, exit 0
- `./target/release/ros-photon-sim study base U16-b > docs/exclusion-study/pieces/A4/base-U16-b.tsv 2> docs/exclusion-study/pieces/A4/base-U16-b.stderr`: start 2026-12-09T16:15:24Z, end 2026-12-09T16:20:18Z, exit 0
- `./target/release/ros-photon-sim study base U20-b > docs/exclusion-study/pieces/A4/base-U20-b.tsv 2> docs/exclusion-study/pieces/A4/base-U20-b.stderr`: start 2026-12-09T16:20:18Z, end 2026-12-09T16:25:11Z, exit 0
- `./target/release/ros-photon-sim study base U23-b > docs/exclusion-study/pieces/A4/base-U23-b.tsv 2> docs/exclusion-study/pieces/A4/base-U23-b.stderr`: start 2026-12-09T16:25:11Z, end 2026-12-09T16:29:51Z, exit 0
- `./target/release/ros-photon-sim study base M5-b > docs/exclusion-study/pieces/A4/base-M5-b.tsv 2> docs/exclusion-study/pieces/A4/base-M5-b.stderr`: start 2026-12-09T16:29:51Z, end 2026-12-09T16:34:16Z, exit 0
- `./target/release/ros-photon-sim study base M8-b > docs/exclusion-study/pieces/A4/base-M8-b.tsv 2> docs/exclusion-study/pieces/A4/base-M8-b.stderr`: start 2026-12-09T16:34:16Z, end 2026-12-09T16:39:03Z, exit 0
- `./target/release/ros-photon-sim study base U28-b > docs/exclusion-study/pieces/A4/base-U28-b.tsv 2> docs/exclusion-study/pieces/A4/base-U28-b.stderr`: start 2026-12-09T16:39:03Z, end 2026-12-09T16:43:49Z, exit 0
