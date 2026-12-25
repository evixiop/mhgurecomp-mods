; hooked at main+0xB8909C; function start main+0xB8909C; detour plugin+0x1D5C; ARM mode
00B8909C: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
00B890A0: 18 b0 8d e2 add        fp, sp, #0x18
00B890A4: 10 8b 2d ed vpush      {d8, d9, d10, d11, d12, d13, d14, d15}
00B890A8: 12 de 4d e2 sub        sp, sp, #0x120
00B890AC: 1f d0 c3 e7 bfc        sp, #0, #4
00B890B0: 00 50 a0 e1 mov        r5, r0
00B890B4: 01 40 a0 e1 mov        r4, r1
00B890B8: 30 00 d5 e5 ldrb       r0, [r5, #0x30]
00B890BC: 00 00 50 e3 cmp        r0, #0
00B890C0: be 00 00 0a beq        #0xb893c0
00B890C4: 05 00 a0 e1 mov        r0, r5
00B890C8: 0c 02 00 eb bl         #0xb89900
00B890CC: 38 00 95 e5 ldr        r0, [r5, #0x38]
00B890D0: 10 01 8d e5 str        r0, [sp, #0x110]
00B890D4: 3c 00 95 e5 ldr        r0, [r5, #0x3c]
00B890D8: 14 01 8d e5 str        r0, [sp, #0x114]
00B890DC: 40 00 95 e5 ldr        r0, [r5, #0x40]
00B890E0: 18 01 8d e5 str        r0, [sp, #0x118]
00B890E4: 44 00 95 e5 ldr        r0, [r5, #0x44]
00B890E8: 1c 01 8d e5 str        r0, [sp, #0x11c]
00B890EC: f8 07 9f e5 ldr        r0, [pc, #0x7f8]
00B890F0: 33 10 d5 e5 ldrb       r1, [r5, #0x33]
00B890F4: 00 00 9f e7 ldr        r0, [pc, r0]
00B890F8: 0a 00 51 e3 cmp        r1, #0xa
00B890FC: 00 00 90 e5 ldr        r0, [r0]
00B89100: 03 00 00 1a bne        #0xb89114
00B89104: db 7e 80 e2 add        r7, r0, #0xdb0
00B89108: 11 ce 8d e2 add        ip, sp, #0x110
00B8910C: 8e 00 97 e8 ldm        r7, {r1, r2, r3, r7}
00B89110: 8e 00 8c e8 stm        ip, {r1, r2, r3, r7}
00B89114: 09 0a 90 ed vldr       s0, [r0, #0x24]
00B89118: c0 0a b5 ee vcmpe.f32  s0, #0
00B8911C: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00B89120: a8 00 00 da ble        #0xb893c8
00B89124: 00 1a b7 ee vmov.f32   s2, #1.000000e+00
00B89128: 2c 2a 95 ed vldr       s4, [r5, #0xb0]
00B8912C: 2d 2a d5 ed vldr       s5, [r5, #0xb4]
00B89130: 2e 3a d5 ed vldr       s7, [r5, #0xb8]
00B89134: 2f 4a d5 ed vldr       s9, [r5, #0xbc]
00B89138: 4c 5a d5 ed vldr       s11, [r5, #0x130]
00B8913C: 54 7a d5 ed vldr       s15, [r5, #0x150]
00B89140: 55 8a 95 ed vldr       s16, [r5, #0x154]
00B89144: 56 1a d5 ed vldr       s3, [r5, #0x158]
00B89148: 57 0a d5 ed vldr       s1, [r5, #0x15c]
00B8914C: 58 6a 95 ed vldr       s12, [r5, #0x160]
00B89150: 59 4a 95 ed vldr       s8, [r5, #0x164]
00B89154: 5a 3a 95 ed vldr       s6, [r5, #0x168]
00B89158: 40 1a 31 ee vsub.f32   s2, s2, s0
00B8915C: 02 6a 61 ee vmul.f32   s13, s2, s4
00B89160: 5b 2a 95 ed vldr       s4, [r5, #0x16c]
00B89164: 25 6a 40 ee vmla.f32   s13, s0, s11
00B89168: 22 2a 61 ee vmul.f32   s5, s2, s5
00B8916C: 03 2a 8d ed vstr       s4, [sp, #0xc]
00B89170: 4d 2a 95 ed vldr       s4, [r5, #0x134]
00B89174: 4e fa d5 ed vldr       s31, [r5, #0x138]
00B89178: 4f ea d5 ed vldr       s29, [r5, #0x13c]
00B8917C: 3b 5a 95 ed vldr       s10, [r5, #0xec]
00B89180: 3a 7a 95 ed vldr       s14, [r5, #0xe8]
00B89184: 39 9a 95 ed vldr       s18, [r5, #0xe4]
00B89188: 38 aa 95 ed vldr       s20, [r5, #0xe0]
00B8918C: 37 ba 95 ed vldr       s22, [r5, #0xdc]
00B89190: 36 ca 95 ed vldr       s24, [r5, #0xd8]
00B89194: 35 5a d5 ed vldr       s11, [r5, #0xd4]
00B89198: 53 da 95 ed vldr       s26, [r5, #0x14c]
00B8919C: 33 ea 95 ed vldr       s28, [r5, #0xcc]
00B891A0: 52 fa 95 ed vldr       s30, [r5, #0x148]
00B891A4: 32 8a d5 ed vldr       s17, [r5, #0xc8]
00B891A8: 34 9a d5 ed vldr       s19, [r5, #0xd0]
00B891AC: 51 aa d5 ed vldr       s21, [r5, #0x144]
00B891B0: 31 ba d5 ed vldr       s23, [r5, #0xc4]
00B891B4: 50 ca d5 ed vldr       s25, [r5, #0x140]
00B891B8: 30 da d5 ed vldr       s27, [r5, #0xc0]
00B891BC: 34 6a cd ed vstr       s13, [sp, #0xd0]
00B891C0: 02 2a 40 ee vmla.f32   s5, s0, s4
00B891C4: 23 2a 21 ee vmul.f32   s4, s2, s7
00B891C8: 2f 2a 00 ee vmla.f32   s4, s0, s31
00B891CC: 0e 3a 61 ee vmul.f32   s7, s2, s28
00B891D0: 0d 3a 40 ee vmla.f32   s7, s0, s26
00B891D4: 35 2a cd ed vstr       s5, [sp, #0xd4]
00B891D8: 28 2a 61 ee vmul.f32   s5, s2, s17
00B891DC: 0f 2a 40 ee vmla.f32   s5, s0, s30
00B891E0: 36 2a 8d ed vstr       s4, [sp, #0xd8]
00B891E4: 24 2a 21 ee vmul.f32   s4, s2, s9
00B891E8: 2e 2a 00 ee vmla.f32   s4, s0, s29
00B891EC: 37 2a 8d ed vstr       s4, [sp, #0xdc]
00B891F0: 2d 2a 21 ee vmul.f32   s4, s2, s27
00B891F4: 2c 2a 00 ee vmla.f32   s4, s0, s25
00B891F8: 38 2a 8d ed vstr       s4, [sp, #0xe0]
00B891FC: 2b 2a 21 ee vmul.f32   s4, s2, s23
00B89200: 2a 2a 00 ee vmla.f32   s4, s0, s21
00B89204: 39 2a 8d ed vstr       s4, [sp, #0xe4]
00B89208: 29 2a 21 ee vmul.f32   s4, s2, s19
00B8920C: 27 2a 00 ee vmla.f32   s4, s0, s15
00B89210: 3a 2a cd ed vstr       s5, [sp, #0xe8]
00B89214: 25 2a 61 ee vmul.f32   s5, s2, s11
00B89218: 3b 3a cd ed vstr       s7, [sp, #0xec]
00B8921C: 0c 3a 61 ee vmul.f32   s7, s2, s24
00B89220: 21 3a 40 ee vmla.f32   s7, s0, s3
00B89224: 08 2a 40 ee vmla.f32   s5, s0, s16
00B89228: 0a 1a 61 ee vmul.f32   s3, s2, s20
00B8922C: 06 1a 40 ee vmla.f32   s3, s0, s12
00B89230: 3c 2a 8d ed vstr       s4, [sp, #0xf0]
00B89234: 0b 2a 21 ee vmul.f32   s4, s2, s22
00B89238: 20 2a 00 ee vmla.f32   s4, s0, s1
00B8923C: 3d 2a cd ed vstr       s5, [sp, #0xf4]
00B89240: 3e 3a cd ed vstr       s7, [sp, #0xf8]
00B89244: 09 0a 61 ee vmul.f32   s1, s2, s18
00B89248: 04 0a 40 ee vmla.f32   s1, s0, s8
00B8924C: 05 4a 21 ee vmul.f32   s8, s2, s10
00B89250: 3f 2a 8d ed vstr       s4, [sp, #0xfc]
00B89254: 07 2a 21 ee vmul.f32   s4, s2, s14
00B89258: 03 2a 00 ee vmla.f32   s4, s0, s6
00B8925C: 03 3a 9d ed vldr       s6, [sp, #0xc]
00B89260: 40 1a cd ed vstr       s3, [sp, #0x100]
00B89264: 41 0a cd ed vstr       s1, [sp, #0x104]
00B89268: 03 4a 00 ee vmla.f32   s8, s0, s6
00B8926C: 42 2a 8d ed vstr       s4, [sp, #0x108]
00B89270: 43 4a 8d ed vstr       s8, [sp, #0x10c]
00B89274: 3c 2a 95 ed vldr       s4, [r5, #0xf0]
00B89278: 3d 1a d5 ed vldr       s3, [r5, #0xf4]
00B8927C: 3e 2a d5 ed vldr       s5, [r5, #0xf8]
00B89280: 3f 3a d5 ed vldr       s7, [r5, #0xfc]
00B89284: 5c 4a d5 ed vldr       s9, [r5, #0x170]
00B89288: 64 6a d5 ed vldr       s13, [r5, #0x190]
00B8928C: 65 7a d5 ed vldr       s15, [r5, #0x194]
00B89290: 66 0a d5 ed vldr       s1, [r5, #0x198]
00B89294: 67 6a 95 ed vldr       s12, [r5, #0x19c]
00B89298: 68 5a 95 ed vldr       s10, [r5, #0x1a0]
00B8929C: 69 4a 95 ed vldr       s8, [r5, #0x1a4]
00B892A0: 6a 3a 95 ed vldr       s6, [r5, #0x1a8]
00B892A4: 02 5a 61 ee vmul.f32   s11, s2, s4
00B892A8: 6b 2a 95 ed vldr       s4, [r5, #0x1ac]
00B892AC: 24 5a 40 ee vmla.f32   s11, s0, s9
00B892B0: 21 1a 61 ee vmul.f32   s3, s2, s3
00B892B4: 03 2a 8d ed vstr       s4, [sp, #0xc]
00B892B8: 5d 2a 95 ed vldr       s4, [r5, #0x174]
00B892BC: 5e fa d5 ed vldr       s31, [r5, #0x178]
00B892C0: 5f ea d5 ed vldr       s29, [r5, #0x17c]
00B892C4: 44 8a 95 ed vldr       s16, [r5, #0x110]
00B892C8: 45 9a 95 ed vldr       s18, [r5, #0x114]
00B892CC: 46 aa 95 ed vldr       s20, [r5, #0x118]
00B892D0: 47 ba 95 ed vldr       s22, [r5, #0x11c]
00B892D4: 48 ca 95 ed vldr       s24, [r5, #0x120]
00B892D8: 49 da 95 ed vldr       s26, [r5, #0x124]
00B892DC: 4a ea 95 ed vldr       s28, [r5, #0x128]
00B892E0: 4b 7a 95 ed vldr       s14, [r5, #0x12c]
00B892E4: 63 4a d5 ed vldr       s9, [r5, #0x18c]
00B892E8: 43 fa 95 ed vldr       s30, [r5, #0x10c]
00B892EC: 62 8a d5 ed vldr       s17, [r5, #0x188]
00B892F0: 42 9a d5 ed vldr       s19, [r5, #0x108]
00B892F4: 61 aa d5 ed vldr       s21, [r5, #0x184]
00B892F8: 41 ba d5 ed vldr       s23, [r5, #0x104]
00B892FC: 60 ca d5 ed vldr       s25, [r5, #0x180]
00B89300: 40 da d5 ed vldr       s27, [r5, #0x100]
00B89304: 24 5a cd ed vstr       s11, [sp, #0x90]
00B89308: 02 1a 40 ee vmla.f32   s3, s0, s4
00B8930C: 22 2a 21 ee vmul.f32   s4, s2, s5
00B89310: 2f 2a 00 ee vmla.f32   s4, s0, s31
00B89314: 0f 2a 61 ee vmul.f32   s5, s2, s30
00B89318: 24 2a 40 ee vmla.f32   s5, s0, s9
00B8931C: 25 1a cd ed vstr       s3, [sp, #0x94]
00B89320: 29 1a 61 ee vmul.f32   s3, s2, s19
00B89324: 28 1a 40 ee vmla.f32   s3, s0, s17
00B89328: 26 2a 8d ed vstr       s4, [sp, #0x98]
00B8932C: 23 2a 21 ee vmul.f32   s4, s2, s7
00B89330: 2e 2a 00 ee vmla.f32   s4, s0, s29
00B89334: 27 2a 8d ed vstr       s4, [sp, #0x9c]
00B89338: 2d 2a 21 ee vmul.f32   s4, s2, s27
00B8933C: 2c 2a 00 ee vmla.f32   s4, s0, s25
00B89340: 28 2a 8d ed vstr       s4, [sp, #0xa0]
00B89344: 2b 2a 21 ee vmul.f32   s4, s2, s23
00B89348: 2a 2a 00 ee vmla.f32   s4, s0, s21
00B8934C: 29 2a 8d ed vstr       s4, [sp, #0xa4]
00B89350: 08 2a 21 ee vmul.f32   s4, s2, s16
00B89354: 26 2a 00 ee vmla.f32   s4, s0, s13
00B89358: 2a 1a cd ed vstr       s3, [sp, #0xa8]
00B8935C: 09 1a 61 ee vmul.f32   s3, s2, s18
00B89360: 2b 2a cd ed vstr       s5, [sp, #0xac]
00B89364: 0a 2a 61 ee vmul.f32   s5, s2, s20
00B89368: 20 2a 40 ee vmla.f32   s5, s0, s1
00B8936C: 27 1a 40 ee vmla.f32   s3, s0, s15
00B89370: 0c 0a 61 ee vmul.f32   s1, s2, s24
00B89374: 05 0a 40 ee vmla.f32   s1, s0, s10
00B89378: 2c 2a 8d ed vstr       s4, [sp, #0xb0]
00B8937C: 0b 2a 21 ee vmul.f32   s4, s2, s22
00B89380: 06 2a 00 ee vmla.f32   s4, s0, s12
00B89384: 2d 1a cd ed vstr       s3, [sp, #0xb4]
00B89388: 2e 2a cd ed vstr       s5, [sp, #0xb8]
00B8938C: 0d 6a 21 ee vmul.f32   s12, s2, s26
00B89390: 04 6a 00 ee vmla.f32   s12, s0, s8
00B89394: 2f 2a 8d ed vstr       s4, [sp, #0xbc]
00B89398: 0e 2a 21 ee vmul.f32   s4, s2, s28
00B8939C: 03 2a 00 ee vmla.f32   s4, s0, s6
00B893A0: 03 3a 9d ed vldr       s6, [sp, #0xc]
00B893A4: 07 1a 21 ee vmul.f32   s2, s2, s14
00B893A8: 30 0a cd ed vstr       s1, [sp, #0xc0]
00B893AC: 31 6a 8d ed vstr       s12, [sp, #0xc4]
00B893B0: 03 1a 00 ee vmla.f32   s2, s0, s6
00B893B4: 32 2a 8d ed vstr       s4, [sp, #0xc8]
00B893B8: 10 0a 11 ee vmov       r0, s2
00B893BC: 40 00 00 ea b          #0xb894c4
00B893C0: 00 00 a0 e3 mov        r0, #0
00B893C4: 45 01 00 ea b          #0xb898e0
00B893C8: b0 00 95 e5 ldr        r0, [r5, #0xb0]
00B893CC: d0 00 8d e5 str        r0, [sp, #0xd0]
00B893D0: b4 00 95 e5 ldr        r0, [r5, #0xb4]
00B893D4: d4 00 8d e5 str        r0, [sp, #0xd4]
00B893D8: b8 00 95 e5 ldr        r0, [r5, #0xb8]
00B893DC: d8 00 8d e5 str        r0, [sp, #0xd8]
00B893E0: bc 00 95 e5 ldr        r0, [r5, #0xbc]
00B893E4: dc 00 8d e5 str        r0, [sp, #0xdc]
00B893E8: c0 00 95 e5 ldr        r0, [r5, #0xc0]
00B893EC: e0 00 8d e5 str        r0, [sp, #0xe0]
00B893F0: c4 00 95 e5 ldr        r0, [r5, #0xc4]
00B893F4: e4 00 8d e5 str        r0, [sp, #0xe4]
00B893F8: c8 00 95 e5 ldr        r0, [r5, #0xc8]
00B893FC: e8 00 8d e5 str        r0, [sp, #0xe8]
00B89400: cc 00 95 e5 ldr        r0, [r5, #0xcc]
00B89404: ec 00 8d e5 str        r0, [sp, #0xec]
00B89408: d0 00 95 e5 ldr        r0, [r5, #0xd0]
00B8940C: f0 00 8d e5 str        r0, [sp, #0xf0]
00B89410: d4 00 95 e5 ldr        r0, [r5, #0xd4]
00B89414: f4 00 8d e5 str        r0, [sp, #0xf4]
00B89418: d8 00 95 e5 ldr        r0, [r5, #0xd8]
00B8941C: f8 00 8d e5 str        r0, [sp, #0xf8]
00B89420: dc 00 95 e5 ldr        r0, [r5, #0xdc]
00B89424: fc 00 8d e5 str        r0, [sp, #0xfc]
00B89428: e0 00 95 e5 ldr        r0, [r5, #0xe0]
00B8942C: 00 01 8d e5 str        r0, [sp, #0x100]
00B89430: e4 00 95 e5 ldr        r0, [r5, #0xe4]
00B89434: 04 01 8d e5 str        r0, [sp, #0x104]
00B89438: e8 00 95 e5 ldr        r0, [r5, #0xe8]
00B8943C: 08 01 8d e5 str        r0, [sp, #0x108]
00B89440: ec 00 95 e5 ldr        r0, [r5, #0xec]
00B89444: 0c 01 8d e5 str        r0, [sp, #0x10c]
00B89448: f0 00 95 e5 ldr        r0, [r5, #0xf0]
00B8944C: 90 00 8d e5 str        r0, [sp, #0x90]
00B89450: f4 00 95 e5 ldr        r0, [r5, #0xf4]
00B89454: 94 00 8d e5 str        r0, [sp, #0x94]
00B89458: f8 00 95 e5 ldr        r0, [r5, #0xf8]
00B8945C: 98 00 8d e5 str        r0, [sp, #0x98]
00B89460: fc 00 95 e5 ldr        r0, [r5, #0xfc]
00B89464: 9c 00 8d e5 str        r0, [sp, #0x9c]
00B89468: 00 01 95 e5 ldr        r0, [r5, #0x100]
00B8946C: a0 00 8d e5 str        r0, [sp, #0xa0]
00B89470: 04 01 95 e5 ldr        r0, [r5, #0x104]
00B89474: a4 00 8d e5 str        r0, [sp, #0xa4]
00B89478: 08 01 95 e5 ldr        r0, [r5, #0x108]
00B8947C: a8 00 8d e5 str        r0, [sp, #0xa8]
00B89480: 0c 01 95 e5 ldr        r0, [r5, #0x10c]
00B89484: ac 00 8d e5 str        r0, [sp, #0xac]
00B89488: 10 01 95 e5 ldr        r0, [r5, #0x110]
00B8948C: b0 00 8d e5 str        r0, [sp, #0xb0]
00B89490: 14 01 95 e5 ldr        r0, [r5, #0x114]
00B89494: b4 00 8d e5 str        r0, [sp, #0xb4]
00B89498: 18 01 95 e5 ldr        r0, [r5, #0x118]
00B8949C: b8 00 8d e5 str        r0, [sp, #0xb8]
00B894A0: 1c 01 95 e5 ldr        r0, [r5, #0x11c]
00B894A4: bc 00 8d e5 str        r0, [sp, #0xbc]
00B894A8: 20 01 95 e5 ldr        r0, [r5, #0x120]
00B894AC: c0 00 8d e5 str        r0, [sp, #0xc0]
00B894B0: 24 01 95 e5 ldr        r0, [r5, #0x124]
00B894B4: c4 00 8d e5 str        r0, [sp, #0xc4]
00B894B8: 28 01 95 e5 ldr        r0, [r5, #0x128]
00B894BC: c8 00 8d e5 str        r0, [sp, #0xc8]
00B894C0: 2c 01 95 e5 ldr        r0, [r5, #0x12c]
00B894C4: cc 00 8d e5 str        r0, [sp, #0xcc]
00B894C8: 20 04 9f e5 ldr        r0, [pc, #0x420]
00B894CC: 18 21 9d e5 ldr        r2, [sp, #0x118]
00B894D0: 00 00 9f e7 ldr        r0, [pc, r0]
00B894D4: 00 10 90 e5 ldr        r1, [r0]
00B894D8: 50 10 8d e5 str        r1, [sp, #0x50]
00B894DC: 04 10 90 e5 ldr        r1, [r0, #4]
00B894E0: 54 10 8d e5 str        r1, [sp, #0x54]
00B894E4: 08 10 90 e5 ldr        r1, [r0, #8]
00B894E8: 58 10 8d e5 str        r1, [sp, #0x58]
00B894EC: 0c 10 90 e5 ldr        r1, [r0, #0xc]
00B894F0: 5c 10 8d e5 str        r1, [sp, #0x5c]
00B894F4: 10 10 90 e5 ldr        r1, [r0, #0x10]
00B894F8: 60 10 8d e5 str        r1, [sp, #0x60]
00B894FC: 14 10 90 e5 ldr        r1, [r0, #0x14]
00B89500: 64 10 8d e5 str        r1, [sp, #0x64]
00B89504: 18 10 90 e5 ldr        r1, [r0, #0x18]
00B89508: 68 10 8d e5 str        r1, [sp, #0x68]
00B8950C: 1c 10 90 e5 ldr        r1, [r0, #0x1c]
00B89510: 6c 10 8d e5 str        r1, [sp, #0x6c]
00B89514: 20 10 90 e5 ldr        r1, [r0, #0x20]
00B89518: 70 10 8d e5 str        r1, [sp, #0x70]
00B8951C: 24 10 90 e5 ldr        r1, [r0, #0x24]
00B89520: 74 10 8d e5 str        r1, [sp, #0x74]
00B89524: 28 10 90 e5 ldr        r1, [r0, #0x28]
00B89528: 78 10 8d e5 str        r1, [sp, #0x78]
00B8952C: 2c 10 90 e5 ldr        r1, [r0, #0x2c]
00B89530: 7c 10 8d e5 str        r1, [sp, #0x7c]
00B89534: 30 10 90 e5 ldr        r1, [r0, #0x30]
00B89538: 80 10 8d e5 str        r1, [sp, #0x80]
00B8953C: 34 10 90 e5 ldr        r1, [r0, #0x34]
00B89540: 84 10 8d e5 str        r1, [sp, #0x84]
00B89544: 38 10 90 e5 ldr        r1, [r0, #0x38]
00B89548: 3c 00 90 e5 ldr        r0, [r0, #0x3c]
00B8954C: 88 10 8d e5 str        r1, [sp, #0x88]
00B89550: 8c 00 8d e5 str        r0, [sp, #0x8c]
00B89554: 98 03 9f e5 ldr        r0, [pc, #0x398]
00B89558: 10 11 9d e5 ldr        r1, [sp, #0x110]
00B8955C: 00 00 9f e7 ldr        r0, [pc, r0]
00B89560: 01 10 42 e0 sub        r1, r2, r1
00B89564: 10 1a 01 ee vmov       s2, r1
00B89568: 00 00 90 e5 ldr        r0, [r0]
00B8956C: 07 0a 90 ed vldr       s0, [r0, #0x1c]
00B89570: c1 1a b8 ee vcvt.f32.s32 s2, s2
00B89574: 1c 11 9d e5 ldr        r1, [sp, #0x11c]
00B89578: 00 0a 30 ee vadd.f32   s0, s0, s0
00B8957C: 01 0a 80 ee vdiv.f32   s0, s0, s2
00B89580: 20 0a 8d ed vstr       s0, [sp, #0x80]
00B89584: 08 0a 90 ed vldr       s0, [r0, #0x20]
00B89588: 14 01 9d e5 ldr        r0, [sp, #0x114]
00B8958C: 00 00 41 e0 sub        r0, r1, r0
00B89590: 50 10 8d e2 add        r1, sp, #0x50
00B89594: 10 0a 01 ee vmov       s2, r0
00B89598: 00 0a 30 ee vadd.f32   s0, s0, s0
00B8959C: 90 00 8d e2 add        r0, sp, #0x90
00B895A0: c1 1a b8 ee vcvt.f32.s32 s2, s2
00B895A4: 01 0a 80 ee vdiv.f32   s0, s0, s2
00B895A8: 21 0a 8d ed vstr       s0, [sp, #0x84]
00B895AC: 8d 55 d2 eb bl         #0x1ebe8
00B895B0: 24 00 95 e5 ldr        r0, [r5, #0x24]
00B895B4: 00 00 50 e3 cmp        r0, #0
00B895B8: 12 00 00 0a beq        #0xb89608
00B895BC: 18 0a 90 ed vldr       s0, [r0, #0x60]
00B895C0: 10 5a 90 ed vldr       s10, [r0, #0x40]
00B895C4: 19 1a 90 ed vldr       s2, [r0, #0x64]
00B895C8: 11 3a 90 ed vldr       s6, [r0, #0x44]
00B895CC: 1a 2a 90 ed vldr       s4, [r0, #0x68]
00B895D0: 12 4a 90 ed vldr       s8, [r0, #0x48]
00B895D4: 41 1a 33 ee vsub.f32   s2, s6, s2
00B895D8: 40 0a 35 ee vsub.f32   s0, s10, s0
00B895DC: 42 2a 34 ee vsub.f32   s4, s8, s4
00B895E0: 01 1a 21 ee vmul.f32   s2, s2, s2
00B895E4: 00 1a 00 ee vmla.f32   s2, s0, s0
00B895E8: 02 1a 02 ee vmla.f32   s2, s4, s4
00B895EC: c1 0a b1 ee vsqrt.f32  s0, s2
00B895F0: c0 0a b4 ee vcmpe.f32  s0, s0
00B895F4: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00B895F8: 03 00 00 7a bvc        #0xb8960c
00B895FC: 41 0a b0 ee vmov.f32   s0, s2
00B89600: f5 99 21 eb bl         #0x13efddc
00B89604: 00 00 00 ea b          #0xb8960c
00B89608: ba 0a 9f ed vldr       s0, [pc, #0x2e8]
00B8960C: d0 10 8d e2 add        r1, sp, #0xd0
00B89610: 90 20 8d e2 add        r2, sp, #0x90
00B89614: 11 3e 8d e2 add        r3, sp, #0x110
00B89618: 04 00 a0 e1 mov        r0, r4
00B8961C: 88 f0 f3 eb bl         #0x885844
00B89620: d4 02 9f e5 ldr        r0, [pc, #0x2d4]
00B89624: 04 10 a0 e1 mov        r1, r4
00B89628: 00 60 9f e7 ldr        r6, [pc, r0]
00B8962C: 00 00 96 e5 ldr        r0, [r6]
00B89630: d4 28 01 eb bl         #0xbd3988
00B89634: 00 00 96 e5 ldr        r0, [r6]
00B89638: 04 10 a0 e1 mov        r1, r4
00B8963C: 01 20 a0 e3 mov        r2, #1
00B89640: 79 29 01 eb bl         #0xbd3c2c
00B89644: 54 00 94 e5 ldr        r0, [r4, #0x54]
00B89648: 02 10 80 e3 orr        r1, r0, #2
00B8964C: 80 00 10 e3 tst        r0, #0x80
00B89650: 54 10 84 e5 str        r1, [r4, #0x54]
00B89654: 15 00 00 0a beq        #0xb896b0
00B89658: 64 10 94 e5 ldr        r1, [r4, #0x64]
00B8965C: ec 00 84 e2 add        r0, r4, #0xec
00B89660: 71 31 00 e3 movw       r3, #0x171
00B89664: c3 0b 80 e2 add        r0, r0, #0x30c00
00B89668: 81 10 81 e0 add        r1, r1, r1, lsl #1
00B8966C: 01 21 90 e7 ldr        r2, [r0, r1, lsl #2]
00B89670: 13 20 de e7 bfi        r2, r3, #0, #0x1f
00B89674: 01 21 80 e7 str        r2, [r0, r1, lsl #2]
00B89678: 64 10 94 e5 ldr        r1, [r4, #0x64]
00B8967C: 81 10 81 e0 add        r1, r1, r1, lsl #1
00B89680: 01 21 90 e7 ldr        r2, [r0, r1, lsl #2]
00B89684: 9f 2f df e7 bfc        r2, #0x1f, #1
00B89688: 01 21 80 e7 str        r2, [r0, r1, lsl #2]
00B8968C: 64 10 94 e5 ldr        r1, [r4, #0x64]
00B89690: 90 2d 94 e5 ldr        r2, [r4, #0xd90]
00B89694: 81 10 81 e0 add        r1, r1, r1, lsl #1
00B89698: 01 01 80 e0 add        r0, r0, r1, lsl #2
00B8969C: 8c 1d 94 e5 ldr        r1, [r4, #0xd8c]
00B896A0: 06 00 80 e9 stmib      r0, {r1, r2}
00B896A4: 64 00 94 e5 ldr        r0, [r4, #0x64]
00B896A8: 01 00 80 e2 add        r0, r0, #1
00B896AC: 64 00 84 e5 str        r0, [r4, #0x64]
00B896B0: 08 00 94 e5 ldr        r0, [r4, #8]
00B896B4: c4 05 90 e5 ldr        r0, [r0, #0x5c4]
00B896B8: 18 60 90 e5 ldr        r6, [r0, #0x18]
00B896BC: 02 00 a0 e3 mov        r0, #2
00B896C0: 5c 83 f3 eb bl         #0x86a438
00B896C4: 14 10 94 e5 ldr        r1, [r4, #0x14]
00B896C8: 01 20 40 e2 sub        r2, r0, #1
00B896CC: 00 00 60 e2 rsb        r0, r0, #0
00B896D0: 02 10 81 e0 add        r1, r1, r2
00B896D4: 00 70 01 e0 and        r7, r1, r0
00B896D8: fc 1f 0f e3 movw       r1, #0xfffc
