; hooked at main+0x9D6F8; function start main+0x9D6F8; detour plugin+0x206C; ARM mode
0009D6F8: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
0009D6FC: 02 8b 2d ed vpush      {d8}
0009D700: 01 40 a0 e1 mov        r4, r1
0009D704: 03 80 a0 e1 mov        r8, r3
0009D708: 02 70 a0 e1 mov        r7, r2
0009D70C: 00 50 a0 e1 mov        r5, r0
0009D710: 08 00 54 e3 cmp        r4, #8
0009D714: 07 00 00 3a blo        #0x9d738
0009D718: 00 00 95 e5 ldr        r0, [r5]
0009D71C: 04 10 a0 e1 mov        r1, r4
0009D720: 07 20 a0 e1 mov        r2, r7
0009D724: 10 33 90 e5 ldr        r3, [r0, #0x310]
0009D728: 05 00 a0 e1 mov        r0, r5
0009D72C: 33 ff 2f e1 blx        r3
0009D730: 00 60 a0 e3 mov        r6, #0
0009D734: 58 00 00 ea b          #0x9d89c
0009D738: 28 04 01 e3 movw       r0, #0x1428
0009D73C: 05 60 a0 e1 mov        r6, r5
0009D740: 01 00 57 e3 cmp        r7, #1
0009D744: 00 90 b6 e7 ldr        sb, [r6, r0]!
0009D748: 31 00 00 ba blt        #0x9d814
0009D74C: e2 8a 99 ed vldr       s16, [sb, #0x388]
0009D750: 05 00 a0 e1 mov        r0, r5
0009D754: 01 10 a0 e3 mov        r1, #1
0009D758: 43 91 ff eb bl         #0x81c6c
0009D75C: 01 00 50 e3 cmp        r0, #1
0009D760: 0d 00 00 1a bne        #0x9d79c
0009D764: 00 00 96 e5 ldr        r0, [r6]
0009D768: e0 14 90 e5 ldr        r1, [r0, #0x4e0]
0009D76C: 01 00 11 e3 tst        r1, #1
0009D770: 09 00 00 1a bne        #0x9d79c
0009D774: 84 24 d0 e5 ldrb       r2, [r0, #0x484]
0009D778: 4a 00 52 e3 cmp        r2, #0x4a
0009D77C: 1b 00 00 0a beq        #0x9d7f0
0009D780: 01 00 58 e3 cmp        r8, #1
0009D784: 18 00 00 0a beq        #0x9d7ec
0009D788: 00 00 58 e3 cmp        r8, #0
0009D78C: 17 00 00 1a bne        #0x9d7f0
0009D790: 08 0a b0 ee vmov.f32   s0, #3.000000e+00
0009D794: 00 8a 28 ee vmul.f32   s16, s16, s0
0009D798: 14 00 00 ea b          #0x9d7f0
0009D79C: 05 00 a0 e1 mov        r0, r5
0009D7A0: 04 10 a0 e3 mov        r1, #4
0009D7A4: 07 12 00 eb bl         #0xa1fc8
0009D7A8: 01 00 50 e3 cmp        r0, #1
0009D7AC: 11 00 00 1a bne        #0x9d7f8
0009D7B0: 00 00 96 e5 ldr        r0, [r6]
0009D7B4: 84 04 d0 e5 ldrb       r0, [r0, #0x484]
0009D7B8: 4a 00 50 e3 cmp        r0, #0x4a
0009D7BC: 0d 00 00 0a beq        #0x9d7f8
0009D7C0: e0 00 9f e5 ldr        r0, [pc, #0xe0]
0009D7C4: 00 00 9f e7 ldr        r0, [pc, r0]
0009D7C8: 00 00 90 e5 ldr        r0, [r0]
0009D7CC: 65 2d 0c eb bl         #0x3a8d68
0009D7D0: 00 00 50 e3 cmp        r0, #0
0009D7D4: 01 00 00 da ble        #0x9d7e0
0009D7D8: 33 0a 9f ed vldr       s0, [pc, #0xcc]
0009D7DC: 00 00 00 ea b          #0x9d7e4
0009D7E0: 32 0a 9f ed vldr       s0, [pc, #0xc8]
0009D7E4: 00 8a 28 ee vmul.f32   s16, s16, s0
0009D7E8: 02 00 00 ea b          #0x9d7f8
0009D7EC: 08 8a 38 ee vadd.f32   s16, s16, s16
0009D7F0: 01 10 81 e3 orr        r1, r1, #1
0009D7F4: e0 14 80 e5 str        r1, [r0, #0x4e0]
0009D7F8: 10 7a 00 ee vmov       s0, r7
0009D7FC: c0 0a b8 ee vcvt.f32.s32 s0, s0
0009D800: 08 0a 20 ee vmul.f32   s0, s0, s16
0009D804: c0 0a bd ee vcvt.s32.f32 s0, s0
0009D808: 10 7a 10 ee vmov       r7, s0
0009D80C: 01 00 57 e3 cmp        r7, #1
0009D810: 01 70 a0 d3 movle      r7, #1
0009D814: 77 00 bf e6 sxth       r0, r7
0009D818: 88 14 00 e3 movw       r1, #0x488
0009D81C: 07 60 a0 e1 mov        r6, r7
0009D820: 00 00 50 e3 cmp        r0, #0
0009D824: 84 00 89 e0 add        r0, sb, r4, lsl #1
0009D828: 10 67 02 c3 movwgt     r6, #0x2710
0009D82C: 02 00 58 e3 cmp        r8, #2
0009D830: b1 10 b0 e1 ldrh       r1, [r0, r1]!
0009D834: 07 60 a0 11 movne      r6, r7
0009D838: 76 70 bf e6 sxth       r7, r6
0009D83C: 76 10 b1 e6 sxtah      r1, r1, r6
0009D840: b0 10 c0 e1 strh       r1, [r0]
0009D844: 05 00 a0 e1 mov        r0, r5
0009D848: 7e 10 a0 e3 mov        r1, #0x7e
0009D84C: 27 4e ff eb bl         #0x710f0
0009D850: 01 00 70 e3 cmn        r0, #1
0009D854: 05 00 00 0a beq        #0x9d870
0009D858: 00 02 89 e0 add        r0, sb, r0, lsl #4
0009D85C: 98 14 00 e3 movw       r1, #0x498
0009D860: 84 00 80 e0 add        r0, r0, r4, lsl #1
0009D864: b1 10 b0 e1 ldrh       r1, [r0, r1]!
0009D868: 07 10 81 e0 add        r1, r1, r7
0009D86C: b0 10 c0 e1 strh       r1, [r0]
0009D870: 05 00 a0 e1 mov        r0, r5
0009D874: 7f 10 a0 e3 mov        r1, #0x7f
0009D878: 1c 4e ff eb bl         #0x710f0
0009D87C: 01 00 70 e3 cmn        r0, #1
0009D880: 05 00 00 0a beq        #0x9d89c
0009D884: 00 02 89 e0 add        r0, sb, r0, lsl #4
0009D888: 98 14 00 e3 movw       r1, #0x498
0009D88C: 84 00 80 e0 add        r0, r0, r4, lsl #1
0009D890: b1 10 b0 e1 ldrh       r1, [r0, r1]!
0009D894: 07 10 81 e0 add        r1, r1, r7
0009D898: b0 10 c0 e1 strh       r1, [r0]
0009D89C: 76 00 bf e6 sxth       r0, r6
0009D8A0: 02 8b bd ec vpop       {d8}
0009D8A4: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
