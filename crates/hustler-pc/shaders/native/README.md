# Programs written anew for the card

From Tequila 0.8.0 (`shaders/native`, commit 2f7e0130), by recompdev and its contributors, GPL-3.0-or-later. Unchanged, but for the place of
`view_heap_layout.hlsli`, which is in `../fidelity` here. `src/render/native.rs` says how they are let in.

Made in this folder with `dxc` of the Windows SDK 10.0.26100 (`dxcompiler.dll` 1.9.2602.17), `dxil.dll` beside it. The instructions of all of them were
compared with those of the programs Tequila 0.8.0 ships: they are the same. Where a step stands behind the command, it is the function of that name in
Tequila's `build_ada_lighting.py` and `build_wave21.py`, on the listing of `dxc -dumpbin`; its `native/tools/meshes/asm.cpp` puts that together again.

| Program | Command | Then |
|---|---|---|
| `0c028454b58543f0.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 0c028454b58543f0.compute.dxil 0c028454b58543f0.compute.hlsl` |  |
| `0d9d1c59733d6340.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 0d9d1c59733d6340.mesh.dxil 0d9d1c59733d6340.mesh.hlsl` |  |
| `0e672d60a143115e.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -D QUAD_MASK=1 -Fo 0e672d60a143115e.quad-mask-pixel.dxil 0e672d60a143115e.pixel.hlsl` |  |
| `0e672d60a143115e.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Fo 0e672d60a143115e.pixel.dxil 0e672d60a143115e.pixel.hlsl` |  |
| `18bbb989c875c8fb.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 18bbb989c875c8fb.mesh.dxil 18bbb989c875c8fb.mesh.hlsl` |  |
| `191ecaed66eea3b1.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -enable-16bit-types -I ../fidelity -Fo 191ecaed66eea3b1.compute.dxil 191ecaed66eea3b1.compute.hlsl` |  |
| `2ee026ab4e20bbd5.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -nologo -WX -Qstrip_reflect -Fo 2ee026ab4e20bbd5.mesh.dxil 2ee026ab4e20bbd5.mesh.hlsl` |  |
| `321d411b20a35ef9.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 321d411b20a35ef9.mesh.dxil 321d411b20a35ef9.mesh.hlsl` |  |
| `3711fdad456538a1.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD=1 -Fo 3711fdad456538a1.quad-mask-pixel.dxil 3711fdad456538a1.pixel.hlsl` |  |
| `3711fdad456538a1.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3711fdad456538a1.pixel.dxil 3711fdad456538a1.pixel.hlsl` |  |
| `3b471c122be79b3e.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3b471c122be79b3e.compute.dxil 3b471c122be79b3e.compute.hlsl` |  |
| `3e28ebd6128bd351.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3e28ebd6128bd351.compute.dxil 3e28ebd6128bd351.compute.hlsl` |  |
| `41b1fbed3ee9b8ff.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 41b1fbed3ee9b8ff.mesh.dxil 41b1fbed3ee9b8ff.mesh.hlsl` | restore_mad |
| `422b8982321f5205.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 422b8982321f5205.compute.dxil 422b8982321f5205.compute.hlsl` |  |
| `488b335d556ef168.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 488b335d556ef168.quad-mask-pixel.dxil 488b335d556ef168.pixel.hlsl` |  |
| `488b335d556ef168.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 488b335d556ef168.pixel.dxil 488b335d556ef168.pixel.hlsl` |  |
| `4e65e4280be47b4b.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 4e65e4280be47b4b.compute.dxil 4e65e4280be47b4b.compute.hlsl` |  |
| `4ee6e34d8e008c63.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 4ee6e34d8e008c63.mesh.dxil 4ee6e34d8e008c63.mesh.hlsl` | restore_mad |
| `565cc0b38920b229.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 565cc0b38920b229.compute.dxil 565cc0b38920b229.compute.hlsl` |  |
| `59b1ba494f18c894.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 59b1ba494f18c894.quad-mask-pixel.dxil 59b1ba494f18c894.pixel.hlsl` | restore_mad, surface_barycentrics |
| `59b1ba494f18c894.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 59b1ba494f18c894.pixel.dxil 59b1ba494f18c894.pixel.hlsl` | restore_mad, surface_barycentrics |
| `5b6eed17c131f881.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 5b6eed17c131f881.compute.dxil 5b6eed17c131f881.compute.hlsl` | restore_mad |
| `5c6224a6bc3a4066.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 5c6224a6bc3a4066.compute.dxil 5c6224a6bc3a4066.compute.hlsl` |  |
| `5cde73a584c9955a.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -nologo -WX -Qstrip_reflect -Fo 5cde73a584c9955a.mesh.dxil 5cde73a584c9955a.mesh.hlsl` |  |
| `5cf00dc39042edaf.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Fo 5cf00dc39042edaf.compute.dxil 5cf00dc39042edaf.compute.hlsl` |  |
| `6539386abadf88c7.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 6539386abadf88c7.quad-mask-pixel.dxil 6539386abadf88c7.pixel.hlsl` |  |
| `6539386abadf88c7.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6539386abadf88c7.pixel.dxil 6539386abadf88c7.pixel.hlsl` |  |
| `6578e6455aa7bedc.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 6578e6455aa7bedc.quad-mask-pixel.dxil 6578e6455aa7bedc.pixel.hlsl` |  |
| `6578e6455aa7bedc.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6578e6455aa7bedc.pixel.dxil 6578e6455aa7bedc.pixel.hlsl` |  |
| `6bb493a39685ddcc.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6bb493a39685ddcc.compute.dxil 6bb493a39685ddcc.compute.hlsl` |  |
| `6e3dd0a722db7fbd.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 6e3dd0a722db7fbd.quad-mask-pixel.dxil 6e3dd0a722db7fbd.pixel.hlsl` |  |
| `6e3dd0a722db7fbd.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6e3dd0a722db7fbd.pixel.dxil 6e3dd0a722db7fbd.pixel.hlsl` |  |
| `792314eae4f7da77.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 792314eae4f7da77.mesh.dxil 792314eae4f7da77.mesh.hlsl` |  |
| `84cab312955c0693.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 84cab312955c0693.compute.dxil 84cab312955c0693.compute.hlsl` |  |
| `84fa3f0e36ec63f4.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 84fa3f0e36ec63f4.quad-mask-pixel.dxil 84fa3f0e36ec63f4.pixel.hlsl` |  |
| `84fa3f0e36ec63f4.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 84fa3f0e36ec63f4.pixel.dxil 84fa3f0e36ec63f4.pixel.hlsl` |  |
| `8f9eb68d0c6dd5cf.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 8f9eb68d0c6dd5cf.compute.dxil 8f9eb68d0c6dd5cf.compute.hlsl` |  |
| `903776ba469c8bac.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 903776ba469c8bac.mesh.dxil 903776ba469c8bac.mesh.hlsl` | restore_mad |
| `9146291b38ea9ce1.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Fo 9146291b38ea9ce1.compute.dxil 9146291b38ea9ce1.compute.hlsl` |  |
| `93cbd0fbe56c13e3.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 93cbd0fbe56c13e3.compute.dxil 93cbd0fbe56c13e3.compute.hlsl` |  |
| `983a4ff5b7f5e8b6.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 983a4ff5b7f5e8b6.quad-mask-pixel.dxil 983a4ff5b7f5e8b6.pixel.hlsl` |  |
| `983a4ff5b7f5e8b6.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 983a4ff5b7f5e8b6.pixel.dxil 983a4ff5b7f5e8b6.pixel.hlsl` |  |
| `9c4c292ae0e257c9.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 9c4c292ae0e257c9.quad-mask-pixel.dxil 9c4c292ae0e257c9.pixel.hlsl` |  |
| `9c4c292ae0e257c9.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9c4c292ae0e257c9.pixel.dxil 9c4c292ae0e257c9.pixel.hlsl` |  |
| `9e67b86ced357358.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 9e67b86ced357358.quad-mask-pixel.dxil 9e67b86ced357358.pixel.hlsl` |  |
| `9e67b86ced357358.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9e67b86ced357358.pixel.dxil 9e67b86ced357358.pixel.hlsl` |  |
| `adb3ace598f95ee2.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo adb3ace598f95ee2.mesh.dxil adb3ace598f95ee2.mesh.hlsl` |  |
| `b0e293b1b8fa5a77.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo b0e293b1b8fa5a77.quad-mask-pixel.dxil b0e293b1b8fa5a77.pixel.hlsl` |  |
| `b0e293b1b8fa5a77.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo b0e293b1b8fa5a77.pixel.dxil b0e293b1b8fa5a77.pixel.hlsl` |  |
| `b36c288fccc767b0.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo b36c288fccc767b0.quad-mask-pixel.dxil b36c288fccc767b0.pixel.hlsl` | restore_mad |
| `b36c288fccc767b0.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo b36c288fccc767b0.pixel.dxil b36c288fccc767b0.pixel.hlsl` | restore_mad |
| `b7a81f5b96f4ca93.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo b7a81f5b96f4ca93.mesh.dxil b7a81f5b96f4ca93.mesh.hlsl` |  |
| `b8ca32a6899b87fb.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo b8ca32a6899b87fb.quad-mask-pixel.dxil b8ca32a6899b87fb.pixel.hlsl` | restore_mad, surface_barycentrics |
| `b8ca32a6899b87fb.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo b8ca32a6899b87fb.pixel.dxil b8ca32a6899b87fb.pixel.hlsl` | restore_mad, surface_barycentrics |
| `bfad8c6743ac5977.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo bfad8c6743ac5977.compute.dxil bfad8c6743ac5977.compute.hlsl` |  |
| `c9443dc523f51e29.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -DQUAD_MASK=1 -Fo c9443dc523f51e29.quad-mask-pixel.dxil c9443dc523f51e29.pixel.hlsl` |  |
| `c9443dc523f51e29.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo c9443dc523f51e29.pixel.dxil c9443dc523f51e29.pixel.hlsl` |  |
| `c94c4c7b5775cc2b.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_debug -Qstrip_reflect -D QUAD_MASK=1 -Fo c94c4c7b5775cc2b.quad-mask-pixel.dxil c94c4c7b5775cc2b.pixel.hlsl` |  |
| `c94c4c7b5775cc2b.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_debug -Qstrip_reflect -Fo c94c4c7b5775cc2b.pixel.dxil c94c4c7b5775cc2b.pixel.hlsl` |  |
| `c962201cddbdd7dd.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo c962201cddbdd7dd.mesh.dxil c962201cddbdd7dd.mesh.hlsl` |  |
| `cb6adcc6da2613ff.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo cb6adcc6da2613ff.compute.dxil cb6adcc6da2613ff.compute.hlsl` |  |
| `d4f7cbbbf181e452.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo d4f7cbbbf181e452.quad-mask-pixel.dxil d4f7cbbbf181e452.pixel.hlsl` | restore_mad |
| `d4f7cbbbf181e452.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo d4f7cbbbf181e452.pixel.dxil d4f7cbbbf181e452.pixel.hlsl` | restore_mad |
| `da22b2adfd4f76d3.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo da22b2adfd4f76d3.mesh.dxil da22b2adfd4f76d3.mesh.hlsl` |  |
| `e535cfd7baac93b8.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e535cfd7baac93b8.compute.dxil e535cfd7baac93b8.compute.hlsl` |  |
| `e5e9af2bbd2c006a.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo e5e9af2bbd2c006a.quad-mask-pixel.dxil e5e9af2bbd2c006a.pixel.hlsl` |  |
| `e5e9af2bbd2c006a.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e5e9af2bbd2c006a.pixel.dxil e5e9af2bbd2c006a.pixel.hlsl` |  |
| `e6d8226a6870f577.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e6d8226a6870f577.compute.dxil e6d8226a6870f577.compute.hlsl` |  |
| `e819d0b31c213166.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -D QUAD_MASK=1 -Fo e819d0b31c213166.quad-mask-pixel.dxil e819d0b31c213166.pixel.hlsl` |  |
| `e819d0b31c213166.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e819d0b31c213166.pixel.dxil e819d0b31c213166.pixel.hlsl` |  |
| `ea2eadde55090b27.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo ea2eadde55090b27.mesh.dxil ea2eadde55090b27.mesh.hlsl` |  |
