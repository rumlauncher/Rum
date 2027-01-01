# Programs written anew for the card

From Tequila (`shaders/native`), by recompdev and its contributors, GPL-3.0-or-later: those marked 1.1.0 from its version 1.1.0, the others from
0.8.0 (commit 2f7e0130). Unchanged, but for the place of
`view_heap_layout.hlsli`, which is in `../fidelity` here. `src/render/native.rs` says how they are let in.

Made in this folder with `dxc` of the Windows SDK 10.0.26100 (`dxcompiler.dll` 1.9.2602.17), `dxil.dll` beside it. The instructions of all of them were
compared with those of the programs Tequila 0.8.0 ships: they are the same. Where a step stands behind the command, it is the function of that name in
Tequila's `build_ada_lighting.py` and `build_wave21.py`, on the listing of `dxc -dumpbin`; its `native/tools/meshes/asm.cpp` puts that together again.

Of version 1.1.0 those are here that Tequila has switched on, and whose pack's program reads the same from the same places in this pack and in the one
Tequila makes (all binding data compared, but for how the views are grouped in tables). `2ee026ab4e20bbd5` is out: Tequila's players traced flickering
lights and shadows to it (489ef8a2).

| Program | Command | Then |
|---|---|---|
| `05393503e72397a3.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 05393503e72397a3.mesh.dxil 05393503e72397a3.mesh.hlsl` | 1.1.0 |
| `06d8cea6aafd5613.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 06d8cea6aafd5613.pixel.dxil 06d8cea6aafd5613.pixel.hlsl` | 1.1.0 |
| `06d8cea6aafd5613.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 06d8cea6aafd5613.quad-mask-pixel.dxil 06d8cea6aafd5613.pixel.hlsl` | 1.1.0 |
| `0a5ecfee6b79e13b.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Fo 0a5ecfee6b79e13b.compute.dxil 0a5ecfee6b79e13b.compute.hlsl` | 1.1.0 |
| `0ae87df57872cddb.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 0ae87df57872cddb.pixel.dxil 0ae87df57872cddb.pixel.hlsl` | 1.1.0 |
| `0ae87df57872cddb.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -D QUAD_MASK=1 -Fo 0ae87df57872cddb.quad-mask-pixel.dxil 0ae87df57872cddb.pixel.hlsl` | 1.1.0 |
| `0c028454b58543f0.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 0c028454b58543f0.compute.dxil 0c028454b58543f0.compute.hlsl` | 1.1.0 |
| `0d28ae160c9e5a6b.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 0d28ae160c9e5a6b.pixel.dxil 0d28ae160c9e5a6b.pixel.hlsl` | 1.1.0 |
| `0d28ae160c9e5a6b.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 0d28ae160c9e5a6b.quad-mask-pixel.dxil 0d28ae160c9e5a6b.pixel.hlsl` | 1.1.0 |
| `0d9d1c59733d6340.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 0d9d1c59733d6340.mesh.dxil 0d9d1c59733d6340.mesh.hlsl` | 1.1.0 |
| `0e672d60a143115e.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Fo 0e672d60a143115e.pixel.dxil 0e672d60a143115e.pixel.hlsl` | 1.1.0 |
| `0e672d60a143115e.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -D QUAD_MASK=1 -Fo 0e672d60a143115e.quad-mask-pixel.dxil 0e672d60a143115e.pixel.hlsl` | 1.1.0 |
| `0ea6fac38d096770.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 0ea6fac38d096770.compute.dxil 0ea6fac38d096770.compute.hlsl` | 1.1.0 |
| `0f50af1be3633c5d.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 0f50af1be3633c5d.mesh.dxil 0f50af1be3633c5d.mesh.hlsl` | 1.1.0 |
| `10efcf59eb60cca7.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 10efcf59eb60cca7.compute.dxil 10efcf59eb60cca7.compute.hlsl` | 1.1.0 |
| `11eeb27c2d15980d.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 11eeb27c2d15980d.compute.dxil 11eeb27c2d15980d.compute.hlsl` | 1.1.0 |
| `144249440a4b420e.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 144249440a4b420e.pixel.dxil 144249440a4b420e.pixel.hlsl` | 1.1.0 |
| `144249440a4b420e.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -D QUAD_MASK=1 -Fo 144249440a4b420e.quad-mask-pixel.dxil 144249440a4b420e.pixel.hlsl` | 1.1.0 |
| `14b229d6926f3e6b.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 14b229d6926f3e6b.mesh.dxil 14b229d6926f3e6b.mesh.hlsl` | 1.1.0 |
| `15ac5676f1960a40.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 15ac5676f1960a40.mesh.dxil 15ac5676f1960a40.mesh.hlsl` | 1.1.0 |
| `166fb96b4a4584e0.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 166fb96b4a4584e0.pixel.dxil 166fb96b4a4584e0.pixel.hlsl` | 1.1.0 |
| `166fb96b4a4584e0.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 166fb96b4a4584e0.quad-mask-pixel.dxil 166fb96b4a4584e0.pixel.hlsl` | 1.1.0 |
| `17e736204a05a105.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 17e736204a05a105.compute.dxil 17e736204a05a105.compute.hlsl` | 1.1.0 |
| `18bbb989c875c8fb.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 18bbb989c875c8fb.mesh.dxil 18bbb989c875c8fb.mesh.hlsl` | 1.1.0 |
| `191ecaed66eea3b1.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -enable-16bit-types -I ../fidelity -Fo 191ecaed66eea3b1.compute.dxil 191ecaed66eea3b1.compute.hlsl` |  |
| `1b76b94a7050f184.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 1b76b94a7050f184.pixel.dxil 1b76b94a7050f184.pixel.hlsl` | 1.1.0 |
| `1b76b94a7050f184.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 1b76b94a7050f184.quad-mask-pixel.dxil 1b76b94a7050f184.pixel.hlsl` | 1.1.0 |
| `291822a279c07067.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 291822a279c07067.compute.dxil 291822a279c07067.compute.hlsl` | 1.1.0 |
| `2f03a2df10503cef.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -I shaders/replace -Fo 2f03a2df10503cef.compute.dxil 2f03a2df10503cef.compute.hlsl` | 1.1.0 |
| `30332cf87c4e0eae.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 30332cf87c4e0eae.mesh.dxil 30332cf87c4e0eae.mesh.hlsl` | 1.1.0 |
| `321d411b20a35ef9.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 321d411b20a35ef9.mesh.dxil 321d411b20a35ef9.mesh.hlsl` | 1.1.0 |
| `345dcf8882797846.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 345dcf8882797846.pixel.dxil 345dcf8882797846.pixel.hlsl` | 1.1.0 |
| `345dcf8882797846.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 345dcf8882797846.quad-mask-pixel.dxil 345dcf8882797846.pixel.hlsl` | 1.1.0 |
| `34d88edf583f3778.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 34d88edf583f3778.compute.dxil 34d88edf583f3778.compute.hlsl` | 1.1.0 |
| `3711fdad456538a1.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3711fdad456538a1.pixel.dxil 3711fdad456538a1.pixel.hlsl` | 1.1.0 |
| `3711fdad456538a1.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD=1 -Fo 3711fdad456538a1.quad-mask-pixel.dxil 3711fdad456538a1.pixel.hlsl` | 1.1.0 |
| `3811b0734e389cd6.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 3811b0734e389cd6.compute.dxil 3811b0734e389cd6.compute.hlsl` | 1.1.0 |
| `3847458f4cebb0ba.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3847458f4cebb0ba.pixel.dxil 3847458f4cebb0ba.pixel.hlsl` | 1.1.0 |
| `3847458f4cebb0ba.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 3847458f4cebb0ba.quad-mask-pixel.dxil 3847458f4cebb0ba.pixel.hlsl` | 1.1.0 |
| `3a087a87f2a2ad3c.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3a087a87f2a2ad3c.mesh.dxil 3a087a87f2a2ad3c.mesh.hlsl` | 1.1.0 |
| `3a79195f06d3ed85.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 3a79195f06d3ed85.compute.dxil 3a79195f06d3ed85.compute.hlsl` | 1.1.0 |
| `3b471c122be79b3e.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3b471c122be79b3e.compute.dxil 3b471c122be79b3e.compute.hlsl` | 1.1.0 |
| `3bdb791705ef14e0.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 3bdb791705ef14e0.pixel.dxil 3bdb791705ef14e0.pixel.hlsl` | 1.1.0 |
| `3bdb791705ef14e0.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 3bdb791705ef14e0.quad-mask-pixel.dxil 3bdb791705ef14e0.pixel.hlsl` | 1.1.0 |
| `3c067b199b10fea2.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3c067b199b10fea2.mesh.dxil 3c067b199b10fea2.mesh.hlsl` | 1.1.0 |
| `3cf39f4495b908d0.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 3cf39f4495b908d0.compute.dxil 3cf39f4495b908d0.compute.hlsl` | 1.1.0 |
| `3d002bca51069e01.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 3d002bca51069e01.compute.dxil 3d002bca51069e01.compute.hlsl` | 1.1.0 |
| `3e28ebd6128bd351.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 3e28ebd6128bd351.compute.dxil 3e28ebd6128bd351.compute.hlsl` | 1.1.0 |
| `3e6992c064c72c10.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 3e6992c064c72c10.mesh.dxil 3e6992c064c72c10.mesh.hlsl` | restore_mad; 1.1.0 |
| `3ec62ecabb36f1d2.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 3ec62ecabb36f1d2.pixel.dxil 3ec62ecabb36f1d2.pixel.hlsl` | restore_mad; 1.1.0 |
| `3ec62ecabb36f1d2.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 3ec62ecabb36f1d2.quad-mask-pixel.dxil 3ec62ecabb36f1d2.pixel.hlsl` | restore_mad; 1.1.0 |
| `41746154e1045330.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 41746154e1045330.mesh.dxil 41746154e1045330.mesh.hlsl` | 1.1.0 |
| `41b1fbed3ee9b8ff.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 41b1fbed3ee9b8ff.mesh.dxil 41b1fbed3ee9b8ff.mesh.hlsl` | restore_mad; 1.1.0 |
| `422b8982321f5205.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 422b8982321f5205.compute.dxil 422b8982321f5205.compute.hlsl` | 1.1.0 |
| `45775836ae4623a8.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 45775836ae4623a8.mesh.dxil 45775836ae4623a8.mesh.hlsl` | 1.1.0 |
| `45ace4127ac61cfd.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 45ace4127ac61cfd.mesh.dxil 45ace4127ac61cfd.mesh.hlsl` | 1.1.0 |
| `48426bae580a080c.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 48426bae580a080c.compute.dxil 48426bae580a080c.compute.hlsl` | 1.1.0 |
| `488b335d556ef168.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 488b335d556ef168.pixel.dxil 488b335d556ef168.pixel.hlsl` | 1.1.0 |
| `488b335d556ef168.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 488b335d556ef168.quad-mask-pixel.dxil 488b335d556ef168.pixel.hlsl` | 1.1.0 |
| `48e74d16cbfa45e3.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D LEONIDA_NATIVE_PACK_TABLES=1 -I ../fidelity -Fo 48e74d16cbfa45e3.pixel.dxil 48e74d16cbfa45e3.pixel.hlsl` | from Mandy b6400f46, after Tequila 1.0.0 |
| `4e65e4280be47b4b.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 4e65e4280be47b4b.compute.dxil 4e65e4280be47b4b.compute.hlsl` | 1.1.0 |
| `4ee6e34d8e008c63.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 4ee6e34d8e008c63.mesh.dxil 4ee6e34d8e008c63.mesh.hlsl` | restore_mad; 1.1.0 |
| `51e19585b4753814.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 51e19585b4753814.compute.dxil 51e19585b4753814.compute.hlsl` | 1.1.0 |
| `55157e536826fe12.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 55157e536826fe12.mesh.dxil 55157e536826fe12.mesh.hlsl` | restore_mad; 1.1.0 |
| `565cc0b38920b229.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 565cc0b38920b229.compute.dxil 565cc0b38920b229.compute.hlsl` | 1.1.0 |
| `59b1ba494f18c894.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 59b1ba494f18c894.pixel.dxil 59b1ba494f18c894.pixel.hlsl` | restore_mad, surface_barycentrics; 1.1.0 |
| `59b1ba494f18c894.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 59b1ba494f18c894.quad-mask-pixel.dxil 59b1ba494f18c894.pixel.hlsl` | restore_mad, surface_barycentrics; 1.1.0 |
| `5ab3a670d8e65f7f.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 5ab3a670d8e65f7f.pixel.dxil 5ab3a670d8e65f7f.pixel.hlsl` | 1.1.0 |
| `5ab3a670d8e65f7f.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 5ab3a670d8e65f7f.quad-mask-pixel.dxil 5ab3a670d8e65f7f.pixel.hlsl` | 1.1.0 |
| `5b6eed17c131f881.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 5b6eed17c131f881.compute.dxil 5b6eed17c131f881.compute.hlsl` | restore_mad; 1.1.0 |
| `5c6224a6bc3a4066.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 5c6224a6bc3a4066.compute.dxil 5c6224a6bc3a4066.compute.hlsl` | 1.1.0 |
| `5cde73a584c9955a.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -nologo -WX -Qstrip_reflect -Fo 5cde73a584c9955a.mesh.dxil 5cde73a584c9955a.mesh.hlsl` | 1.1.0 |
| `5cf00dc39042edaf.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Fo 5cf00dc39042edaf.compute.dxil 5cf00dc39042edaf.compute.hlsl` | 1.1.0 |
| `62f761fb777fc811.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 62f761fb777fc811.pixel.dxil 62f761fb777fc811.pixel.hlsl` | 1.1.0 |
| `62f761fb777fc811.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 62f761fb777fc811.quad-mask-pixel.dxil 62f761fb777fc811.pixel.hlsl` | 1.1.0 |
| `6539386abadf88c7.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D LEAVE_OUT=1 -Fo 6539386abadf88c7.pixel.dxil 6539386abadf88c7.pixel.hlsl` | 1.1.0 |
| `6539386abadf88c7.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -D LEAVE_OUT=1 -Fo 6539386abadf88c7.quad-mask-pixel.dxil 6539386abadf88c7.pixel.hlsl` | 1.1.0 |
| `6578e6455aa7bedc.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6578e6455aa7bedc.pixel.dxil 6578e6455aa7bedc.pixel.hlsl` | 1.1.0 |
| `6578e6455aa7bedc.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 6578e6455aa7bedc.quad-mask-pixel.dxil 6578e6455aa7bedc.pixel.hlsl` | 1.1.0 |
| `68029c67dca01425.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 68029c67dca01425.compute.dxil 68029c67dca01425.compute.hlsl` | 1.1.0 |
| `687c4d958d918550.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 687c4d958d918550.pixel.dxil 687c4d958d918550.pixel.hlsl` | 1.1.0 |
| `687c4d958d918550.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 687c4d958d918550.quad-mask-pixel.dxil 687c4d958d918550.pixel.hlsl` | 1.1.0 |
| `6bb493a39685ddcc.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6bb493a39685ddcc.compute.dxil 6bb493a39685ddcc.compute.hlsl` | 1.1.0 |
| `6e3dd0a722db7fbd.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 6e3dd0a722db7fbd.pixel.dxil 6e3dd0a722db7fbd.pixel.hlsl` | 1.1.0 |
| `6e3dd0a722db7fbd.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 6e3dd0a722db7fbd.quad-mask-pixel.dxil 6e3dd0a722db7fbd.pixel.hlsl` | 1.1.0 |
| `7333603e0e1b4e90.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 7333603e0e1b4e90.pixel.dxil 7333603e0e1b4e90.pixel.hlsl` | 1.1.0 |
| `7333603e0e1b4e90.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 7333603e0e1b4e90.quad-mask-pixel.dxil 7333603e0e1b4e90.pixel.hlsl` | 1.1.0 |
| `764ca63daec9c616.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 764ca63daec9c616.compute.dxil 764ca63daec9c616.compute.hlsl` | 1.1.0 |
| `773e5dd5d74eba77.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 773e5dd5d74eba77.compute.dxil 773e5dd5d74eba77.compute.hlsl` | 1.1.0 |
| `792314eae4f7da77.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 792314eae4f7da77.mesh.dxil 792314eae4f7da77.mesh.hlsl` | 1.1.0 |
| `7bdefdfde461f6e3.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 7bdefdfde461f6e3.pixel.dxil 7bdefdfde461f6e3.pixel.hlsl` | 1.1.0 |
| `7bdefdfde461f6e3.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 7bdefdfde461f6e3.quad-mask-pixel.dxil 7bdefdfde461f6e3.pixel.hlsl` | 1.1.0 |
| `81f23cdc52f59a69.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 81f23cdc52f59a69.pixel.dxil 81f23cdc52f59a69.pixel.hlsl` | 1.1.0 |
| `81f23cdc52f59a69.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 81f23cdc52f59a69.quad-mask-pixel.dxil 81f23cdc52f59a69.pixel.hlsl` | 1.1.0 |
| `8321022826281144.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 8321022826281144.mesh.dxil 8321022826281144.mesh.hlsl` | 1.1.0 |
| `84cab312955c0693.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 84cab312955c0693.compute.dxil 84cab312955c0693.compute.hlsl` | 1.1.0 |
| `84fa3f0e36ec63f4.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 84fa3f0e36ec63f4.pixel.dxil 84fa3f0e36ec63f4.pixel.hlsl` | 1.1.0 |
| `84fa3f0e36ec63f4.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 84fa3f0e36ec63f4.quad-mask-pixel.dxil 84fa3f0e36ec63f4.pixel.hlsl` | 1.1.0 |
| `8563c39d693b36d0.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 8563c39d693b36d0.mesh.dxil 8563c39d693b36d0.mesh.hlsl` | 1.1.0 |
| `87649fe3f22a8ade.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 87649fe3f22a8ade.pixel.dxil 87649fe3f22a8ade.pixel.hlsl` | 1.1.0 |
| `87649fe3f22a8ade.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 87649fe3f22a8ade.quad-mask-pixel.dxil 87649fe3f22a8ade.pixel.hlsl` | 1.1.0 |
| `87bf9e3f2bf2f052.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 87bf9e3f2bf2f052.compute.dxil 87bf9e3f2bf2f052.compute.hlsl` | 1.1.0 |
| `8866d7d19733564c.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 8866d7d19733564c.pixel.dxil 8866d7d19733564c.pixel.hlsl` | 1.1.0 |
| `8866d7d19733564c.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo 8866d7d19733564c.quad-mask-pixel.dxil 8866d7d19733564c.pixel.hlsl` | 1.1.0 |
| `889d32cc4e668148.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 889d32cc4e668148.compute.dxil 889d32cc4e668148.compute.hlsl` | 1.1.0 |
| `89036e16fa081505.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 89036e16fa081505.mesh.dxil 89036e16fa081505.mesh.hlsl` | 1.1.0 |
| `89a622617919c92a.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 89a622617919c92a.mesh.dxil 89a622617919c92a.mesh.hlsl` | restore_mad; 1.1.0 |
| `8ded0d53f8c51e1f.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo 8ded0d53f8c51e1f.mesh.dxil 8ded0d53f8c51e1f.mesh.hlsl` | 1.1.0 |
| `8f690b0f5dbbce02.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 8f690b0f5dbbce02.mesh.dxil 8f690b0f5dbbce02.mesh.hlsl` | 1.1.0 |
| `8f9eb68d0c6dd5cf.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 8f9eb68d0c6dd5cf.compute.dxil 8f9eb68d0c6dd5cf.compute.hlsl` | 1.1.0 |
| `903776ba469c8bac.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 903776ba469c8bac.mesh.dxil 903776ba469c8bac.mesh.hlsl` | restore_mad; 1.1.0 |
| `910b4be059bfb28f.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 910b4be059bfb28f.mesh.dxil 910b4be059bfb28f.mesh.hlsl` | restore_mad; 1.1.0 |
| `9146291b38ea9ce1.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Gis -Fo 9146291b38ea9ce1.compute.dxil 9146291b38ea9ce1.compute.hlsl` | 1.1.0 |
| `93b71ecaee341239.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 93b71ecaee341239.mesh.dxil 93b71ecaee341239.mesh.hlsl` | restore_mad; 1.1.0 |
| `93cbd0fbe56c13e3.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 93cbd0fbe56c13e3.compute.dxil 93cbd0fbe56c13e3.compute.hlsl` | 1.1.0 |
| `94d281151ca58b4f.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 94d281151ca58b4f.pixel.dxil 94d281151ca58b4f.pixel.hlsl` | 1.1.0 |
| `94d281151ca58b4f.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 94d281151ca58b4f.quad-mask-pixel.dxil 94d281151ca58b4f.pixel.hlsl` | 1.1.0 |
| `983a4ff5b7f5e8b6.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 983a4ff5b7f5e8b6.pixel.dxil 983a4ff5b7f5e8b6.pixel.hlsl` | 1.1.0 |
| `983a4ff5b7f5e8b6.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 983a4ff5b7f5e8b6.quad-mask-pixel.dxil 983a4ff5b7f5e8b6.pixel.hlsl` | 1.1.0 |
| `9a33a94e28209a2f.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9a33a94e28209a2f.compute.dxil 9a33a94e28209a2f.compute.hlsl` | 1.1.0 |
| `9b330a4c15bc3e97.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo 9b330a4c15bc3e97.mesh.dxil 9b330a4c15bc3e97.mesh.hlsl` | restore_mad; 1.1.0 |
| `9bfc2a16c35cb95b.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9bfc2a16c35cb95b.mesh.dxil 9bfc2a16c35cb95b.mesh.hlsl` | 1.1.0 |
| `9c4c292ae0e257c9.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9c4c292ae0e257c9.pixel.dxil 9c4c292ae0e257c9.pixel.hlsl` | 1.1.0 |
| `9c4c292ae0e257c9.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 9c4c292ae0e257c9.quad-mask-pixel.dxil 9c4c292ae0e257c9.pixel.hlsl` | 1.1.0 |
| `9e67b86ced357358.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo 9e67b86ced357358.pixel.dxil 9e67b86ced357358.pixel.hlsl` | 1.1.0 |
| `9e67b86ced357358.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo 9e67b86ced357358.quad-mask-pixel.dxil 9e67b86ced357358.pixel.hlsl` | 1.1.0 |
| `adb3ace598f95ee2.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo adb3ace598f95ee2.mesh.dxil adb3ace598f95ee2.mesh.hlsl` | 1.1.0 |
| `adc5c689b0552cc2.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo adc5c689b0552cc2.mesh.dxil adc5c689b0552cc2.mesh.hlsl` | restore_mad; 1.1.0 |
| `b0e293b1b8fa5a77.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo b0e293b1b8fa5a77.pixel.dxil b0e293b1b8fa5a77.pixel.hlsl` | 1.1.0 |
| `b0e293b1b8fa5a77.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo b0e293b1b8fa5a77.quad-mask-pixel.dxil b0e293b1b8fa5a77.pixel.hlsl` | 1.1.0 |
| `b36c288fccc767b0.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo b36c288fccc767b0.pixel.dxil b36c288fccc767b0.pixel.hlsl` | restore_mad; 1.1.0 |
| `b36c288fccc767b0.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo b36c288fccc767b0.quad-mask-pixel.dxil b36c288fccc767b0.pixel.hlsl` | restore_mad; 1.1.0 |
| `b3d05023ed08e15e.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo b3d05023ed08e15e.pixel.dxil b3d05023ed08e15e.pixel.hlsl` | 1.1.0 |
| `b3d05023ed08e15e.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo b3d05023ed08e15e.quad-mask-pixel.dxil b3d05023ed08e15e.pixel.hlsl` | 1.1.0 |
| `b3fab6a7f39d1a6a.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo b3fab6a7f39d1a6a.pixel.dxil b3fab6a7f39d1a6a.pixel.hlsl` | 1.1.0 |
| `b3fab6a7f39d1a6a.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -D QUAD_MASK=1 -Fo b3fab6a7f39d1a6a.quad-mask-pixel.dxil b3fab6a7f39d1a6a.pixel.hlsl` | 1.1.0 |
| `b7a81f5b96f4ca93.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo b7a81f5b96f4ca93.mesh.dxil b7a81f5b96f4ca93.mesh.hlsl` | 1.1.0 |
| `b8ca32a6899b87fb.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo b8ca32a6899b87fb.pixel.dxil b8ca32a6899b87fb.pixel.hlsl` | restore_mad, surface_barycentrics; 1.1.0 |
| `b8ca32a6899b87fb.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo b8ca32a6899b87fb.quad-mask-pixel.dxil b8ca32a6899b87fb.pixel.hlsl` | restore_mad, surface_barycentrics; 1.1.0 |
| `ba8d52f4ea1a1bac.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo ba8d52f4ea1a1bac.mesh.dxil ba8d52f4ea1a1bac.mesh.hlsl` | 1.1.0 |
| `bfad8c6743ac5977.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo bfad8c6743ac5977.compute.dxil bfad8c6743ac5977.compute.hlsl` | 1.1.0 |
| `c51614f3ef3daea4.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo c51614f3ef3daea4.pixel.dxil c51614f3ef3daea4.pixel.hlsl` | 1.1.0 |
| `c51614f3ef3daea4.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo c51614f3ef3daea4.quad-mask-pixel.dxil c51614f3ef3daea4.pixel.hlsl` | 1.1.0 |
| `c9443dc523f51e29.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo c9443dc523f51e29.pixel.dxil c9443dc523f51e29.pixel.hlsl` | 1.1.0 |
| `c9443dc523f51e29.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -DQUAD_MASK=1 -Fo c9443dc523f51e29.quad-mask-pixel.dxil c9443dc523f51e29.pixel.hlsl` | 1.1.0 |
| `c94c4c7b5775cc2b.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_debug -Qstrip_reflect -Fo c94c4c7b5775cc2b.pixel.dxil c94c4c7b5775cc2b.pixel.hlsl` | 1.1.0 |
| `c94c4c7b5775cc2b.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_debug -Qstrip_reflect -D QUAD_MASK=1 -Fo c94c4c7b5775cc2b.quad-mask-pixel.dxil c94c4c7b5775cc2b.pixel.hlsl` | 1.1.0 |
| `c962201cddbdd7dd.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo c962201cddbdd7dd.mesh.dxil c962201cddbdd7dd.mesh.hlsl` | 1.1.0 |
| `cb6adcc6da2613ff.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo cb6adcc6da2613ff.compute.dxil cb6adcc6da2613ff.compute.hlsl` | 1.1.0 |
| `cf43bdbfc75c9296.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo cf43bdbfc75c9296.mesh.dxil cf43bdbfc75c9296.mesh.hlsl` | place_texcoord9; 1.1.0 |
| `d4f7cbbbf181e452.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo d4f7cbbbf181e452.pixel.dxil d4f7cbbbf181e452.pixel.hlsl` | restore_mad; 1.1.0 |
| `d4f7cbbbf181e452.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo d4f7cbbbf181e452.quad-mask-pixel.dxil d4f7cbbbf181e452.pixel.hlsl` | restore_mad; 1.1.0 |
| `da22b2adfd4f76d3.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo da22b2adfd4f76d3.mesh.dxil da22b2adfd4f76d3.mesh.hlsl` | 1.1.0 |
| `db875f50a166bd91.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo db875f50a166bd91.mesh.dxil db875f50a166bd91.mesh.hlsl` | 1.1.0 |
| `e06a21f3cea46973.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e06a21f3cea46973.compute.dxil e06a21f3cea46973.compute.hlsl` | 1.1.0 |
| `e2bfb4680f41ceec.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e2bfb4680f41ceec.mesh.dxil e2bfb4680f41ceec.mesh.hlsl` | 1.1.0 |
| `e535cfd7baac93b8.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e535cfd7baac93b8.compute.dxil e535cfd7baac93b8.compute.hlsl` | 1.1.0 |
| `e5e9af2bbd2c006a.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e5e9af2bbd2c006a.pixel.dxil e5e9af2bbd2c006a.pixel.hlsl` | 1.1.0 |
| `e5e9af2bbd2c006a.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo e5e9af2bbd2c006a.quad-mask-pixel.dxil e5e9af2bbd2c006a.pixel.hlsl` | 1.1.0 |
| `e6d8226a6870f577.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo e6d8226a6870f577.compute.dxil e6d8226a6870f577.compute.hlsl` | 1.1.0 |
| `e819d0b31c213166.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e819d0b31c213166.pixel.dxil e819d0b31c213166.pixel.hlsl` | 1.1.0 |
| `e819d0b31c213166.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -D QUAD_MASK=1 -Fo e819d0b31c213166.quad-mask-pixel.dxil e819d0b31c213166.pixel.hlsl` | 1.1.0 |
| `e8468d7df5c4e670.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e8468d7df5c4e670.mesh.dxil e8468d7df5c4e670.mesh.hlsl` | 1.1.0 |
| `e8acddeb40f14cdf.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo e8acddeb40f14cdf.mesh.dxil e8acddeb40f14cdf.mesh.hlsl` | 1.1.0 |
| `ea2eadde55090b27.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo ea2eadde55090b27.mesh.dxil ea2eadde55090b27.mesh.hlsl` | 1.1.0 |
| `ea8689d4263d085e.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo ea8689d4263d085e.pixel.dxil ea8689d4263d085e.pixel.hlsl` | 1.1.0 |
| `ea8689d4263d085e.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo ea8689d4263d085e.quad-mask-pixel.dxil ea8689d4263d085e.pixel.hlsl` | 1.1.0 |
| `ee41ebc3eb3fbbdc.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo ee41ebc3eb3fbbdc.pixel.dxil ee41ebc3eb3fbbdc.pixel.hlsl` | 1.1.0 |
| `ee41ebc3eb3fbbdc.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo ee41ebc3eb3fbbdc.quad-mask-pixel.dxil ee41ebc3eb3fbbdc.pixel.hlsl` | 1.1.0 |
| `ee8a444586dfe30d.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Fo ee8a444586dfe30d.pixel.dxil ee8a444586dfe30d.pixel.hlsl` | 1.1.0 |
| `ee8a444586dfe30d.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -D QUAD_MASK=1 -Fo ee8a444586dfe30d.quad-mask-pixel.dxil ee8a444586dfe30d.pixel.hlsl` | 1.1.0 |
| `eea21ef295437d8e.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo eea21ef295437d8e.mesh.dxil eea21ef295437d8e.mesh.hlsl` | 1.1.0 |
| `f507ff49d4aadd4b.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo f507ff49d4aadd4b.mesh.dxil f507ff49d4aadd4b.mesh.hlsl` | 1.1.0 |
| `f753697c1c03772b.compute.dxil` | `dxc -T cs_6_6 -E main -HV 2021 -O3 -WX -Qstrip_reflect -Fo f753697c1c03772b.compute.dxil f753697c1c03772b.compute.hlsl` | 1.1.0 |
| `f95c2dcd205a0f5f.pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo f95c2dcd205a0f5f.pixel.dxil f95c2dcd205a0f5f.pixel.hlsl` | 1.1.0 |
| `f95c2dcd205a0f5f.quad-mask-pixel.dxil` | `dxc -T ps_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -D QUAD_MASK=1 -Fo f95c2dcd205a0f5f.quad-mask-pixel.dxil f95c2dcd205a0f5f.pixel.hlsl` | 1.1.0 |
| `ff2afa5e9a460ff0.mesh.dxil` | `dxc -T ms_6_6 -E main -HV 2021 -O3 -Gis -Qstrip_reflect -Fo ff2afa5e9a460ff0.mesh.dxil ff2afa5e9a460ff0.mesh.hlsl` | restore_mad; 1.1.0 |
