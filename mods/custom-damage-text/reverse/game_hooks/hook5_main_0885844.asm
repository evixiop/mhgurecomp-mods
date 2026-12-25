; hooked at main+0x885844; function start main+0x885844; detour plugin+0x1DC0; ARM mode
00885844: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00885848: 1c b0 8d e2 add        fp, sp, #0x1c
0088584C: 04 d0 4d e2 sub        sp, sp, #4
00885850: 10 8b 2d ed vpush      {d8, d9, d10, d11, d12, d13, d14, d15}
00885854: 9e df 4d e2 sub        sp, sp, #0x278
00885858: 1f d0 c3 e7 bfc        sp, #0, #4
0088585C: 00 80 a0 e1 mov        r8, r0
00885860: 23 0e 8d e2 add        r0, sp, #0x230
00885864: 40 8a b0 ee vmov.f32   s16, s0
00885868: 03 70 a0 e1 mov        r7, r3
0088586C: 02 a0 a0 e1 mov        sl, r2
00885870: 01 90 a0 e1 mov        sb, r1
00885874: 33 91 de eb bl         #0x29d48
00885878: 00 00 99 e5 ldr        r0, [sb]
0088587C: f0 01 8d e5 str        r0, [sp, #0x1f0]
00885880: 10 0a 01 ee vmov       s2, r0
00885884: 04 10 99 e5 ldr        r1, [sb, #4]
00885888: 00 12 8d e5 str        r1, [sp, #0x200]
0088588C: 10 1a 05 ee vmov       s10, r1
00885890: 23 1e 8d e2 add        r1, sp, #0x230
00885894: 08 20 99 e5 ldr        r2, [sb, #8]
00885898: 10 22 8d e5 str        r2, [sp, #0x210]
0088589C: 90 2a 00 ee vmov       s1, r2
008858A0: 10 30 99 e5 ldr        r3, [sb, #0x10]
008858A4: f4 31 8d e5 str        r3, [sp, #0x1f4]
008858A8: 10 3a 07 ee vmov       s14, r3
008858AC: 14 60 99 e5 ldr        r6, [sb, #0x14]
008858B0: 04 62 8d e5 str        r6, [sp, #0x204]
008858B4: 10 6a 00 ee vmov       s0, r6
008858B8: 18 60 99 e5 ldr        r6, [sb, #0x18]
008858BC: 14 62 8d e5 str        r6, [sp, #0x214]
008858C0: 20 00 99 e5 ldr        r0, [sb, #0x20]
008858C4: f8 01 8d e5 str        r0, [sp, #0x1f8]
008858C8: 24 40 99 e5 ldr        r4, [sb, #0x24]
008858CC: 08 42 8d e5 str        r4, [sp, #0x208]
008858D0: 10 4a 06 ee vmov       s12, r4
008858D4: 00 40 a0 e3 mov        r4, #0
008858D8: 28 50 99 e5 ldr        r5, [sb, #0x28]
008858DC: 18 52 8d e5 str        r5, [sp, #0x218]
008858E0: 0d 3a 99 ed vldr       s6, [sb, #0x34]
008858E4: 0c 2a 99 ed vldr       s4, [sb, #0x30]
008858E8: 08 90 8d e5 str        sb, [sp, #8]
008858EC: 0e 4a 99 ed vldr       s8, [sb, #0x38]
008858F0: 03 5a 25 ee vmul.f32   s10, s10, s6
008858F4: 02 5a 01 ee vmla.f32   s10, s2, s4
008858F8: 10 0a 01 ee vmov       s2, r0
008858FC: 03 0a 20 ee vmul.f32   s0, s0, s6
00885900: 03 3a 26 ee vmul.f32   s6, s12, s6
00885904: 02 0a 07 ee vmla.f32   s0, s14, s4
00885908: 10 6a 06 ee vmov       s12, r6
0088590C: 10 5a 07 ee vmov       s14, r5
00885910: fe 05 a0 e3 mov        r0, #0x3f800000
00885914: 02 3a 01 ee vmla.f32   s6, s2, s4
00885918: 84 5a 00 ee vmla.f32   s10, s1, s8
0088591C: 04 0a 06 ee vmla.f32   s0, s12, s8
00885920: 04 3a 07 ee vmla.f32   s6, s14, s8
00885924: 45 1a b1 ee vneg.f32   s2, s10
00885928: 40 0a b1 ee vneg.f32   s0, s0
0088592C: 88 1a 8d ed vstr       s2, [sp, #0x220]
00885930: 43 1a b1 ee vneg.f32   s2, s6
00885934: 89 0a 8d ed vstr       s0, [sp, #0x224]
00885938: 8a 1a 8d ed vstr       s2, [sp, #0x228]
0088593C: 1c 42 8d e5 str        r4, [sp, #0x21c]
00885940: 0c 42 8d e5 str        r4, [sp, #0x20c]
00885944: fc 41 8d e5 str        r4, [sp, #0x1fc]
00885948: 2c 02 8d e5 str        r0, [sp, #0x22c]
0088594C: 1b 0e 8d e2 add        r0, sp, #0x1b0
00885950: 55 b6 e6 eb bl         #0x2332ac
00885954: 17 0e 8d e2 add        r0, sp, #0x170
00885958: 0a 10 a0 e1 mov        r1, sl
0088595C: 52 b6 e6 eb bl         #0x2332ac
00885960: 08 00 a0 e1 mov        r0, r8
00885964: 07 10 a0 e1 mov        r1, r7
00885968: ba e8 ff eb bl         #0x87fc58
0088596C: 0a 0a 9a ed vldr       s0, [sl, #0x28]
00885970: 0e 1a 9a ed vldr       s2, [sl, #0x38]
00885974: 00 2a bf ee vmov.f32   s4, #-1.000000e+00
00885978: 00 ba b7 ee vmov.f32   s22, #1.000000e+00
0088597C: 00 aa 81 ee vdiv.f32   s20, s2, s0
00885980: 40 1a 32 ee vsub.f32   s2, s4, s0
00885984: 4a 0a 20 ee vnmul.f32  s0, s0, s20
00885988: 01 0a 80 ee vdiv.f32   s0, s0, s2
0088598C: 0b 0a 80 fe vmaxnm.f32 s0, s0, s22
00885990: 0b 0a 30 ee vadd.f32   s0, s0, s22
00885994: 21 ad 2d eb bl         #0x13f0e20
00885998: 0c a0 8d e5 str        sl, [sp, #0xc]
0088599C: 40 9a b0 ee vmov.f32   s18, s0
008859A0: 0a ca 9a ed vldr       s24, [sl, #0x28]
008859A4: 0c 01 98 e5 ldr        r0, [r8, #0x10c]
008859A8: 50 14 e0 e7 ubfx       r1, r0, #8, #1
008859AC: c0 ca b5 ee vcmpe.f32  s24, #0
008859B0: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
008859B4: 01 40 00 43 movwmi     r4, #1
008859B8: 04 00 51 e1 cmp        r1, r4
008859BC: 04 00 00 0a beq        #0x8859d4
008859C0: ff 1e 01 e3 movw       r1, #0x1eff
008859C4: 01 00 00 e0 and        r0, r0, r1
008859C8: 04 04 80 e1 orr        r0, r0, r4, lsl #8
008859CC: 02 0a 80 e3 orr        r0, r0, #0x2000
008859D0: 0c 01 88 e5 str        r0, [r8, #0x10c]
008859D4: 01 0a 10 e3 tst        r0, #0x1000
008859D8: 02 10 a0 13 movne      r1, #2
008859DC: 11 06 df 17 bfine      r0, r1, #0xc, #0x14
008859E0: 0c 01 88 15 strne      r0, [r8, #0x10c]
008859E4: 08 00 98 e5 ldr        r0, [r8, #8]
008859E8: c8 45 90 e5 ldr        r4, [r0, #0x5c8]
008859EC: 02 00 a0 e3 mov        r0, #2
008859F0: 18 50 94 e5 ldr        r5, [r4, #0x18]
008859F4: 8f 92 ff eb bl         #0x86a438
008859F8: 14 10 98 e5 ldr        r1, [r8, #0x14]
008859FC: fc af 0f e3 movw       sl, #0xfffc
00885A00: 01 20 40 e2 sub        r2, r0, #1
00885A04: 00 00 60 e2 rsb        r0, r0, #0
00885A08: 03 a0 40 e3 movt       sl, #3
00885A0C: 02 10 81 e0 add        r1, r1, r2
00885A10: 00 70 01 e0 and        r7, r1, r0
00885A14: 05 11 0a e0 and        r1, sl, r5, lsl #2
00885A18: 14 70 88 e5 str        r7, [r8, #0x14]
00885A1C: 01 10 82 e0 add        r1, r2, r1
00885A20: 00 00 01 e0 and        r0, r1, r0
00885A24: 18 10 98 e5 ldr        r1, [r8, #0x18]
00885A28: 0f 60 80 e2 add        r6, r0, #0xf
00885A2C: 1f 60 c3 e7 bfc        r6, #0, #4
00885A30: 06 00 87 e0 add        r0, r7, r6
00885A34: 01 00 50 e1 cmp        r0, r1
00885A38: 0c 00 00 9a bls        #0x885a70
00885A3C: ff 0f 00 e3 movw       r0, #0xfff
00885A40: 00 50 86 e0 add        r5, r6, r0
00885A44: 48 0f 9f e5 ldr        r0, [pc, #0xf48]
00885A48: 1f 50 cb e7 bfc        r5, #0, #0xc
00885A4C: 05 10 a0 e1 mov        r1, r5
00885A50: 00 00 9f e7 ldr        r0, [pc, r0]
00885A54: 00 00 90 e5 ldr        r0, [r0]
00885A58: 80 f2 0c eb bl         #0xbc2460
00885A5C: 00 70 a0 e1 mov        r7, r0
00885A60: 00 00 57 e3 cmp        r7, #0
00885A64: 14 70 88 e5 str        r7, [r8, #0x14]
00885A68: 05 00 80 10 addne      r0, r0, r5
00885A6C: 18 00 88 e5 str        r0, [r8, #0x18]
00885A70: 06 00 87 e0 add        r0, r7, r6
00885A74: 08 60 a0 e1 mov        r6, r8
00885A78: 00 00 57 e3 cmp        r7, #0
00885A7C: 14 00 88 e5 str        r0, [r8, #0x14]
00885A80: 94 7d 88 e5 str        r7, [r8, #0xd94]
00885A84: 54 01 b6 e5 ldr        r0, [r6, #0x154]!
00885A88: 04 10 96 e5 ldr        r1, [r6, #4]
00885A8C: 01 00 80 e3 orr        r0, r0, #1
00885A90: 03 00 86 e8 stm        r6, {r0, r1}
00885A94: ae 02 00 0a beq        #0x886554
00885A98: 18 00 94 e5 ldr        r0, [r4, #0x18]
00885A9C: 24 10 94 e5 ldr        r1, [r4, #0x24]
00885AA0: 00 21 0a e0 and        r2, sl, r0, lsl #2
00885AA4: 07 00 a0 e1 mov        r0, r7
00885AA8: e0 a8 2d eb bl         #0x13efe30
00885AAC: 00 20 00 e3 movw       r2, #0
00885AB0: fe 15 a0 e3 mov        r1, #0x3f800000
00885AB4: 00 00 a0 e3 mov        r0, #0
00885AB8: 52 3f 8d e2 add        r3, sp, #0x148
00885ABC: 4b da b0 ee vmov.f32   s26, s22
00885AC0: 4b ea b0 ee vmov.f32   s28, s22
00885AC4: 4b aa f0 ee vmov.f32   s21, s22
00885AC8: 80 2f 4b e3 movt       r2, #0xbf80
00885ACC: f0 10 8d e5 str        r1, [sp, #0xf0]
00885AD0: f4 10 8d e5 str        r1, [sp, #0xf4]
00885AD4: f8 10 8d e5 str        r1, [sp, #0xf8]
00885AD8: fc 10 8d e5 str        r1, [sp, #0xfc]
00885ADC: 00 11 8d e5 str        r1, [sp, #0x100]
00885AE0: 04 11 8d e5 str        r1, [sp, #0x104]
00885AE4: 08 01 8d e5 str        r0, [sp, #0x108]
00885AE8: 0c 11 8d e5 str        r1, [sp, #0x10c]
00885AEC: 10 21 8d e5 str        r2, [sp, #0x110]
00885AF0: 14 11 8d e5 str        r1, [sp, #0x114]
00885AF4: 18 11 8d e5 str        r1, [sp, #0x118]
00885AF8: 1c 11 8d e5 str        r1, [sp, #0x11c]
00885AFC: 20 21 8d e5 str        r2, [sp, #0x120]
00885B00: 24 11 8d e5 str        r1, [sp, #0x124]
00885B04: 28 01 8d e5 str        r0, [sp, #0x128]
00885B08: 2c 11 8d e5 str        r1, [sp, #0x12c]
00885B0C: 30 11 8d e5 str        r1, [sp, #0x130]
00885B10: 34 21 8d e5 str        r2, [sp, #0x134]
00885B14: 38 11 8d e5 str        r1, [sp, #0x138]
00885B18: 3c 11 8d e5 str        r1, [sp, #0x13c]
00885B1C: 40 11 8d e5 str        r1, [sp, #0x140]
00885B20: 44 21 8d e5 str        r2, [sp, #0x144]
00885B24: 07 00 83 e8 stm        r3, {r0, r1, r2}
00885B28: 54 21 8d e5 str        r2, [sp, #0x154]
00885B2C: 58 11 8d e5 str        r1, [sp, #0x158]
00885B30: 5c 11 8d e5 str        r1, [sp, #0x15c]
00885B34: 60 21 8d e5 str        r2, [sp, #0x160]
00885B38: 64 21 8d e5 str        r2, [sp, #0x164]
00885B3C: 68 01 8d e5 str        r0, [sp, #0x168]
00885B40: 6c 11 8d e5 str        r1, [sp, #0x16c]
00885B44: f0 10 8d e2 add        r1, sp, #0xf0
00885B48: 70 20 8d e2 add        r2, sp, #0x70
00885B4C: 7b 0a 9d ed vldr       s0, [sp, #0x1ec]
00885B50: 77 1a 9d ed vldr       s2, [sp, #0x1dc]
00885B54: 73 2a 9d ed vldr       s4, [sp, #0x1cc]
00885B58: 6c 3a 9d ed vldr       s6, [sp, #0x1b0]
00885B5C: 6d 4a 9d ed vldr       s8, [sp, #0x1b4]
00885B60: 6e 5a 9d ed vldr       s10, [sp, #0x1b8]
00885B64: 6f 6a 9d ed vldr       s12, [sp, #0x1bc]
00885B68: 7a 7a 9d ed vldr       s14, [sp, #0x1e8]
00885B6C: 76 0a dd ed vldr       s1, [sp, #0x1d8]
00885B70: 72 1a dd ed vldr       s3, [sp, #0x1c8]
00885B74: 79 2a dd ed vldr       s5, [sp, #0x1e4]
00885B78: 75 3a dd ed vldr       s7, [sp, #0x1d4]
00885B7C: 71 4a dd ed vldr       s9, [sp, #0x1c4]
00885B80: 78 5a dd ed vldr       s11, [sp, #0x1e0]
00885B84: 74 6a dd ed vldr       s13, [sp, #0x1d0]
00885B88: 70 7a dd ed vldr       s15, [sp, #0x1c0]
00885B8C: 03 00 00 ea b          #0x885ba0
00885B90: 05 aa d3 ed vldr       s21, [r3, #0x14]
00885B94: 06 ea 93 ed vldr       s28, [r3, #0x18]
00885B98: 07 da 93 ed vldr       s26, [r3, #0x1c]
00885B9C: 10 00 80 e2 add        r0, r0, #0x10
00885BA0: 00 30 81 e0 add        r3, r1, r0
00885BA4: aa fa 27 ee vmul.f32   s30, s15, s21
00885BA8: a4 8a 6a ee vmul.f32   s17, s21, s9
00885BAC: a1 9a 6a ee vmul.f32   s19, s21, s3
00885BB0: 82 aa 6a ee vmul.f32   s21, s21, s4
00885BB4: 00 50 82 e0 add        r5, r2, r0
00885BB8: 00 ba d3 ed vldr       s23, [r3]
00885BBC: 86 aa 4b ee vmla.f32   s21, s23, s12
00885BC0: 2b fa 03 ee vmla.f32   s30, s6, s23
00885BC4: 84 8a 4b ee vmla.f32   s17, s23, s8
00885BC8: 85 9a 4b ee vmla.f32   s19, s23, s10
00885BCC: 01 aa 4e ee vmla.f32   s21, s28, s2
00885BD0: 8e fa 06 ee vmla.f32   s30, s13, s28
00885BD4: 23 8a 4e ee vmla.f32   s17, s28, s7
00885BD8: 20 9a 4e ee vmla.f32   s19, s28, s1
00885BDC: 00 aa 4d ee vmla.f32   s21, s26, s0
00885BE0: 8d fa 05 ee vmla.f32   s30, s11, s26
00885BE4: 22 8a 4d ee vmla.f32   s17, s26, s5
00885BE8: 07 9a 4d ee vmla.f32   s19, s26, s14
00885BEC: c0 aa f5 ee vcmpe.f32  s21, #0
00885BF0: 00 fa 85 ed vstr       s30, [r5]
00885BF4: 01 8a c5 ed vstr       s17, [r5, #4]
00885BF8: 02 9a c5 ed vstr       s19, [r5, #8]
00885BFC: 03 aa c5 ed vstr       s21, [r5, #0xc]
00885C00: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885C04: 08 00 00 da ble        #0x885c2c
00885C08: 2a da 8b ee vdiv.f32   s26, s22, s21
00885C0C: 0f ea 2d ee vmul.f32   s28, s26, s30
00885C10: 28 fa 2d ee vmul.f32   s30, s26, s17
00885C14: 29 8a 6d ee vmul.f32   s17, s26, s19
00885C18: 2a da 2d ee vmul.f32   s26, s26, s21
00885C1C: 00 ea 85 ed vstr       s28, [r5]
00885C20: 01 fa 85 ed vstr       s30, [r5, #4]
00885C24: 02 8a c5 ed vstr       s17, [r5, #8]
00885C28: 03 da 85 ed vstr       s26, [r5, #0xc]
00885C2C: 70 00 50 e3 cmp        r0, #0x70
00885C30: d6 ff ff 1a bne        #0x885b90
00885C34: c0 ca b5 ee vcmpe.f32  s24, #0
00885C38: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885C3C: fd 00 00 5a bpl        #0x886038
00885C40: 2c da 9d ed vldr       s26, [sp, #0xb0]
00885C44: 1c 0a 9d ed vldr       s0, [sp, #0x70]
00885C48: 20 3a 9d ed vldr       s6, [sp, #0x80]
00885C4C: 1d 1a 9d ed vldr       s2, [sp, #0x74]
00885C50: 2d fa 9d ed vldr       s30, [sp, #0xb4]
00885C54: 21 5a 9d ed vldr       s10, [sp, #0x84]
00885C58: 1e 2a 9d ed vldr       s4, [sp, #0x78]
00885C5C: 2e ea 9d ed vldr       s28, [sp, #0xb8]
00885C60: 22 4a 9d ed vldr       s8, [sp, #0x88]
00885C64: 4d 0a 30 ee vsub.f32   s0, s0, s26
00885C68: 4e 4a 34 ee vsub.f32   s8, s8, s28
00885C6C: 4e 2a 32 ee vsub.f32   s4, s4, s28
00885C70: 4f 5a 35 ee vsub.f32   s10, s10, s30
00885C74: 4d 3a 33 ee vsub.f32   s6, s6, s26
00885C78: 4f 1a 31 ee vsub.f32   s2, s2, s30
00885C7C: 00 8a 64 ee vmul.f32   s17, s8, s0
00885C80: 02 aa 65 ee vmul.f32   s21, s10, s4
00885C84: 42 8a 43 ee vmls.f32   s17, s6, s4
00885C88: 41 aa 44 ee vmls.f32   s21, s8, s2
00885C8C: 01 9a 63 ee vmul.f32   s19, s6, s2
00885C90: 40 9a 45 ee vmls.f32   s19, s10, s0
00885C94: a8 1a 28 ee vmul.f32   s2, s17, s17
00885C98: aa 1a 0a ee vmla.f32   s2, s21, s21
00885C9C: a9 1a 09 ee vmla.f32   s2, s19, s19
00885CA0: c1 0a b1 ee vsqrt.f32  s0, s2
00885CA4: c0 0a b4 ee vcmpe.f32  s0, s0
00885CA8: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885CAC: 01 00 00 7a bvc        #0x885cb8
00885CB0: 41 0a b0 ee vmov.f32   s0, s2
00885CB4: 48 a8 2d eb bl         #0x13efddc
00885CB8: dd ca 9f ed vldr       s24, [pc, #0x374]
00885CBC: cc 0a b4 ee vcmpe.f32  s0, s24
00885CC0: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885CC4: 04 00 00 4a bmi        #0x885cdc
00885CC8: 00 1a b7 ee vmov.f32   s2, #1.000000e+00
00885CCC: 00 0a 81 ee vdiv.f32   s0, s2, s0
00885CD0: 29 9a 60 ee vmul.f32   s19, s0, s19
00885CD4: 28 8a 60 ee vmul.f32   s17, s0, s17
00885CD8: 2a aa 60 ee vmul.f32   s21, s0, s21
00885CDC: 28 0a 2f ee vmul.f32   s0, s30, s17
00885CE0: 2a 0a 0d ee vmla.f32   s0, s26, s21
00885CE4: 04 aa cd ed vstr       s21, [sp, #0x10]
00885CE8: 05 8a cd ed vstr       s17, [sp, #0x14]
00885CEC: 06 9a cd ed vstr       s19, [sp, #0x18]
00885CF0: 25 fa 9d ed vldr       s30, [sp, #0x94]
00885CF4: 26 da 9d ed vldr       s26, [sp, #0x98]
00885CF8: 34 1a 9d ed vldr       s2, [sp, #0xd0]
00885CFC: 2a 2a 9d ed vldr       s4, [sp, #0xa8]
00885D00: 36 3a 9d ed vldr       s6, [sp, #0xd8]
00885D04: 29 4a 9d ed vldr       s8, [sp, #0xa4]
00885D08: 35 5a 9d ed vldr       s10, [sp, #0xd4]
00885D0C: 29 0a 0e ee vmla.f32   s0, s28, s19
00885D10: 24 ea 9d ed vldr       s28, [sp, #0x90]
00885D14: 4e 6a 31 ee vsub.f32   s12, s2, s28
00885D18: 4d 1a 32 ee vsub.f32   s2, s4, s26
00885D1C: 4d 2a 33 ee vsub.f32   s4, s6, s26
00885D20: 4f 3a 34 ee vsub.f32   s6, s8, s30
00885D24: 4f 4a 35 ee vsub.f32   s8, s10, s30
00885D28: 40 0a b1 ee vneg.f32   s0, s0
00885D2C: 02 aa 63 ee vmul.f32   s21, s6, s4
00885D30: 06 8a 61 ee vmul.f32   s17, s2, s12
00885D34: 44 aa 41 ee vmls.f32   s21, s2, s8
00885D38: 07 0a 8d ed vstr       s0, [sp, #0x1c]
00885D3C: 28 0a 9d ed vldr       s0, [sp, #0xa0]
00885D40: 4e 0a 30 ee vsub.f32   s0, s0, s28
00885D44: 42 8a 40 ee vmls.f32   s17, s0, s4
00885D48: 04 9a 60 ee vmul.f32   s19, s0, s8
00885D4C: 46 9a 43 ee vmls.f32   s19, s6, s12
00885D50: a8 1a 28 ee vmul.f32   s2, s17, s17
00885D54: aa 1a 0a ee vmla.f32   s2, s21, s21
00885D58: a9 1a 09 ee vmla.f32   s2, s19, s19
00885D5C: c1 0a b1 ee vsqrt.f32  s0, s2
00885D60: c0 0a b4 ee vcmpe.f32  s0, s0
00885D64: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885D68: 01 00 00 7a bvc        #0x885d74
00885D6C: 41 0a b0 ee vmov.f32   s0, s2
00885D70: 19 a8 2d eb bl         #0x13efddc
00885D74: cc 0a b4 ee vcmpe.f32  s0, s24
00885D78: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885D7C: 04 00 00 4a bmi        #0x885d94
00885D80: 00 1a b7 ee vmov.f32   s2, #1.000000e+00
00885D84: 00 0a 81 ee vdiv.f32   s0, s2, s0
00885D88: 29 9a 60 ee vmul.f32   s19, s0, s19
00885D8C: 28 8a 60 ee vmul.f32   s17, s0, s17
00885D90: 2a aa 60 ee vmul.f32   s21, s0, s21
00885D94: 28 0a 2f ee vmul.f32   s0, s30, s17
00885D98: 2a 0a 0e ee vmla.f32   s0, s28, s21
00885D9C: 08 aa cd ed vstr       s21, [sp, #0x20]
00885DA0: 09 8a cd ed vstr       s17, [sp, #0x24]
00885DA4: 0a 9a cd ed vstr       s19, [sp, #0x28]
00885DA8: 1c ea 9d ed vldr       s28, [sp, #0x70]
00885DAC: 24 1a 9d ed vldr       s2, [sp, #0x90]
00885DB0: 1d fa 9d ed vldr       s30, [sp, #0x74]
00885DB4: 22 2a 9d ed vldr       s4, [sp, #0x88]
00885DB8: 26 3a 9d ed vldr       s6, [sp, #0x98]
00885DBC: 21 4a 9d ed vldr       s8, [sp, #0x84]
00885DC0: 25 5a 9d ed vldr       s10, [sp, #0x94]
00885DC4: 29 0a 0d ee vmla.f32   s0, s26, s19
00885DC8: 1e da 9d ed vldr       s26, [sp, #0x78]
00885DCC: 4e 6a 31 ee vsub.f32   s12, s2, s28
00885DD0: 4d 1a 32 ee vsub.f32   s2, s4, s26
00885DD4: 4d 2a 33 ee vsub.f32   s4, s6, s26
00885DD8: 4f 3a 34 ee vsub.f32   s6, s8, s30
00885DDC: 4f 4a 35 ee vsub.f32   s8, s10, s30
00885DE0: 40 0a b1 ee vneg.f32   s0, s0
00885DE4: 02 aa 63 ee vmul.f32   s21, s6, s4
00885DE8: 06 8a 61 ee vmul.f32   s17, s2, s12
00885DEC: 44 aa 41 ee vmls.f32   s21, s2, s8
00885DF0: 0b 0a 8d ed vstr       s0, [sp, #0x2c]
00885DF4: 20 0a 9d ed vldr       s0, [sp, #0x80]
00885DF8: 4e 0a 30 ee vsub.f32   s0, s0, s28
00885DFC: 42 8a 40 ee vmls.f32   s17, s0, s4
00885E00: 04 9a 60 ee vmul.f32   s19, s0, s8
00885E04: 46 9a 43 ee vmls.f32   s19, s6, s12
00885E08: a8 1a 28 ee vmul.f32   s2, s17, s17
00885E0C: aa 1a 0a ee vmla.f32   s2, s21, s21
00885E10: a9 1a 09 ee vmla.f32   s2, s19, s19
00885E14: c1 0a b1 ee vsqrt.f32  s0, s2
00885E18: c0 0a b4 ee vcmpe.f32  s0, s0
00885E1C: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885E20: 01 00 00 7a bvc        #0x885e2c
00885E24: 41 0a b0 ee vmov.f32   s0, s2
00885E28: eb a7 2d eb bl         #0x13efddc
00885E2C: cc 0a b4 ee vcmpe.f32  s0, s24
00885E30: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00885E34: 04 00 00 4a bmi        #0x885e4c
00885E38: 00 1a b7 ee vmov.f32   s2, #1.000000e+00
00885E3C: 00 0a 81 ee vdiv.f32   s0, s2, s0
00885E40: 29 9a 60 ee vmul.f32   s19, s0, s19
00885E44: 28 8a 60 ee vmul.f32   s17, s0, s17
00885E48: 2a aa 60 ee vmul.f32   s21, s0, s21
00885E4C: 28 0a 2f ee vmul.f32   s0, s30, s17
00885E50: 2a 0a 0e ee vmla.f32   s0, s28, s21
00885E54: 0c aa cd ed vstr       s21, [sp, #0x30]
00885E58: 0d 8a cd ed vstr       s17, [sp, #0x34]
00885E5C: 0e 9a cd ed vstr       s19, [sp, #0x38]
00885E60: 2d 1a 9d ed vldr       s2, [sp, #0xb4]
00885E64: 35 fa 9d ed vldr       s30, [sp, #0xd4]
00885E68: 31 5a 9d ed vldr       s10, [sp, #0xc4]
00885E6C: 2e 2a 9d ed vldr       s4, [sp, #0xb8]
00885E70: 36 ea 9d ed vldr       s28, [sp, #0xd8]
00885E74: 32 4a 9d ed vldr       s8, [sp, #0xc8]
00885E78: 30 3a 9d ed vldr       s6, [sp, #0xc0]
00885E7C: 29 0a 0d ee vmla.f32   s0, s26, s19
00885E80: 34 da 9d ed vldr       s26, [sp, #0xd0]
