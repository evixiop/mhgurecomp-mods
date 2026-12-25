; hooked at main+0x178660; function start main+0x178660; detour plugin+0x1D4; ARM mode
00178660: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
00178664: 02 8b 2d ed vpush      {d8}
00178668: 03 50 a0 e1 mov        r5, r3
0017866C: 01 40 a0 e1 mov        r4, r1
00178670: 02 60 a0 e1 mov        r6, r2
00178674: 00 80 a0 e1 mov        r8, r0
00178678: 06 10 d5 e5 ldrb       r1, [r5, #6]
0017867C: 06 00 a0 e1 mov        r0, r6
00178680: 36 09 fd eb bl         #0xbab60
00178684: 30 10 d4 e5 ldrb       r1, [r4, #0x30]
00178688: 2c 70 9d e5 ldr        r7, [sp, #0x2c]
0017868C: 01 00 11 e3 tst        r1, #1
00178690: 02 00 00 1a bne        #0x1786a0
00178694: fe 05 a0 e3 mov        r0, #0x3f800000
00178698: 00 00 87 e5 str        r0, [r7]
0017869C: 41 00 00 ea b          #0x1787a8
001786A0: 02 00 d0 e5 ldrb       r0, [r0, #2]
001786A4: 28 90 9d e5 ldr        sb, [sp, #0x28]
001786A8: 10 0a 00 ee vmov       s0, r0
001786AC: 06 00 a0 e1 mov        r0, r6
001786B0: 40 8a b8 ee vcvt.f32.u32 s16, s0
001786B4: 98 09 fd eb bl         #0xbad1c
001786B8: 01 00 50 e3 cmp        r0, #1
001786BC: 04 00 00 1a bne        #0x1786d4
001786C0: 0e 0a ba ee vmov.f32   s0, #-1.500000e+01
001786C4: 00 8a 38 ee vadd.f32   s16, s16, s0
001786C8: c0 8a b5 ee vcmpe.f32  s16, #0
001786CC: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
001786D0: 5f 8a 9f 4d vldrmi     s16, [pc, #0x17c]
001786D4: 00 00 59 e3 cmp        sb, #0
001786D8: 03 00 00 0a beq        #0x1786ec
001786DC: 48 0a b0 ee vmov.f32   s0, s16
001786E0: 09 00 a0 e1 mov        r0, sb
001786E4: b7 d2 04 eb bl         #0x2ad1c8
001786E8: 40 8b b0 ee vmov.f64   d8, d0
001786EC: 20 07 0b e3 movw       r0, #0xb720
001786F0: 00 00 d6 e7 ldrb       r0, [r6, r0]
001786F4: 00 00 50 e3 cmp        r0, #0
001786F8: 07 00 00 0a beq        #0x17871c
001786FC: 00 00 96 e5 ldr        r0, [r6]
00178700: 06 10 d5 e5 ldrb       r1, [r5, #6]
00178704: 8c 21 90 e5 ldr        r2, [r0, #0x18c]
00178708: 06 00 a0 e1 mov        r0, r6
0017870C: 32 ff 2f e1 blx        r2
00178710: 4f 1a 9f ed vldr       s2, [pc, #0x13c]
00178714: 00 0a 38 ee vadd.f32   s0, s16, s0
00178718: 01 8f 00 f2 vmax.f32   d8, d0, d1
0017871C: 4d 0a 9f ed vldr       s0, [pc, #0x134]
00178720: 00 00 59 e3 cmp        sb, #0
00178724: 00 0a 88 ee vdiv.f32   s0, s16, s0
00178728: 00 0a 87 ed vstr       s0, [r7]
0017872C: 1d 00 00 0a beq        #0x1787a8
00178730: c4 03 01 e3 movw       r0, #0x13c4
00178734: 30 70 9d e5 ldr        r7, [sp, #0x30]
00178738: 00 00 99 e7 ldr        r0, [sb, r0]
0017873C: d4 04 d0 e5 ldrb       r0, [r0, #0x4d4]
00178740: 0a 00 50 e3 cmp        r0, #0xa
00178744: d2 ff ff 0a beq        #0x178694
00178748: 06 00 50 e3 cmp        r0, #6
0017874C: 0a 00 00 0a beq        #0x17877c
00178750: 04 00 50 e3 cmp        r0, #4
00178754: 13 00 00 1a bne        #0x1787a8
00178758: 00 00 99 e5 ldr        r0, [sb]
0017875C: e4 12 90 e5 ldr        r1, [r0, #0x2e4]
00178760: 09 00 a0 e1 mov        r0, sb
00178764: 31 ff 2f e1 blx        r1
00178768: 01 00 50 e3 cmp        r0, #1
0017876C: 08 00 00 0a beq        #0x178794
00178770: a4 00 07 e3 movw       r0, #0x70a4
00178774: bd 0f 43 e3 movt       r0, #0x3fbd
00178778: c6 ff ff ea b          #0x178698
0017877C: 00 00 99 e5 ldr        r0, [sb]
00178780: e4 12 90 e5 ldr        r1, [r0, #0x2e4]
00178784: 09 00 a0 e1 mov        r0, sb
00178788: 31 ff 2f e1 blx        r1
0017878C: 01 00 50 e3 cmp        r0, #1
00178790: 2c 00 00 1a bne        #0x178848
00178794: 00 00 99 e5 ldr        r0, [sb]
00178798: 54 14 90 e5 ldr        r1, [r0, #0x454]
0017879C: 09 00 a0 e1 mov        r0, sb
001787A0: 31 ff 2f e1 blx        r1
001787A4: 00 0a 87 ed vstr       s0, [r7]
001787A8: 52 10 d4 e5 ldrb       r1, [r4, #0x52]
001787AC: 0c 00 51 e3 cmp        r1, #0xc
001787B0: 05 00 00 0a beq        #0x1787cc
001787B4: 12 00 51 e3 cmp        r1, #0x12
001787B8: 05 00 00 0a beq        #0x1787d4
001787BC: 02 00 a0 e3 mov        r0, #2
001787C0: 0d 00 51 e3 cmp        r1, #0xd
001787C4: 03 00 a0 03 moveq      r0, #3
001787C8: 02 00 00 ea b          #0x1787d8
001787CC: 04 00 a0 e3 mov        r0, #4
001787D0: 00 00 00 ea b          #0x1787d8
001787D4: 00 00 a0 e3 mov        r0, #0
001787D8: 06 00 c4 e5 strb       r0, [r4, #6]
001787DC: 00 70 a0 e3 mov        r7, #0
001787E0: 40 00 94 e5 ldr        r0, [r4, #0x40]
001787E4: 1f 00 c0 e7 bfc        r0, #0, #1
001787E8: 40 00 84 e5 str        r0, [r4, #0x40]
001787EC: 30 00 d4 e5 ldrb       r0, [r4, #0x30]
001787F0: 04 00 10 e3 tst        r0, #4
001787F4: 10 00 00 0a beq        #0x17883c
001787F8: 08 00 a0 e1 mov        r0, r8
001787FC: 06 10 a0 e1 mov        r1, r6
00178800: 05 20 a0 e1 mov        r2, r5
00178804: 61 d5 ff eb bl         #0x16dd90
00178808: 02 00 50 e3 cmp        r0, #2
0017880C: 03 00 00 0a beq        #0x178820
00178810: 01 00 50 e3 cmp        r0, #1
00178814: 08 00 00 1a bne        #0x17883c
00178818: 07 00 a0 e3 mov        r0, #7
0017881C: 00 00 00 ea b          #0x178824
00178820: 06 00 a0 e3 mov        r0, #6
00178824: 06 00 c4 e5 strb       r0, [r4, #6]
00178828: 13 00 a0 e3 mov        r0, #0x13
0017882C: 01 70 a0 e3 mov        r7, #1
00178830: b2 05 c4 e1 strh       r0, [r4, #0x52]
00178834: fe 00 a0 e3 mov        r0, #0xfe
00178838: 55 00 c4 e5 strb       r0, [r4, #0x55]
0017883C: 07 00 a0 e1 mov        r0, r7
00178840: 02 8b bd ec vpop       {d8}
00178844: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
