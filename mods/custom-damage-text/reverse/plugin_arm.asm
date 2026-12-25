; ARM-mode linear sweep: literal pools / data may decode as instructions.
; PC-relative comments are local observations, not a full data-flow proof.
00000080: 18 00 9f e5 ldr        r0, [pc, #0x18] ; [0x000000A0]=0x0000F3E0; relocated pointer -> plugin+0x0000F3E0
00000084: 18 30 9f e5 ldr        r3, [pc, #0x18] ; [0x000000A4]=0x0000F3E0; relocated pointer -> plugin+0x0000F3E0
00000088: 00 00 53 e1 cmp        r3, r0
0000008C: 1e ff 2f 01 bxeq       lr
00000090: 10 30 9f e5 ldr        r3, [pc, #0x10] ; [0x000000A8]=0x00000000; GOT/relocation -> _ITM_deregisterTMCloneTable
00000094: 00 00 53 e3 cmp        r3, #0
00000098: 1e ff 2f 01 bxeq       lr
0000009C: 13 ff 2f e1 bx         r3
000000A0: e0 f3 00 00 andeq      pc, r0, r0, ror #7
000000A4: e0 f3 00 00 andeq      pc, r0, r0, ror #7
000000A8: 00 00 00 00 andeq      r0, r0, r0
000000AC: 24 00 9f e5 ldr        r0, [pc, #0x24] ; [0x000000D8]=0x0000F3E0; relocated pointer -> plugin+0x0000F3E0
000000B0: 24 30 9f e5 ldr        r3, [pc, #0x24] ; [0x000000DC]=0x0000F3E0; relocated pointer -> plugin+0x0000F3E0
000000B4: 00 30 43 e0 sub        r3, r3, r0
000000B8: a3 1f a0 e1 lsr        r1, r3, #0x1f
000000BC: 43 11 81 e0 add        r1, r1, r3, asr #2
000000C0: c1 10 b0 e1 asrs       r1, r1, #1
000000C4: 1e ff 2f 01 bxeq       lr
000000C8: 10 30 9f e5 ldr        r3, [pc, #0x10] ; [0x000000E0]=0x00000000; GOT/relocation -> _ITM_registerTMCloneTable
000000CC: 00 00 53 e3 cmp        r3, #0
000000D0: 1e ff 2f 01 bxeq       lr
000000D4: 13 ff 2f e1 bx         r3
000000D8: e0 f3 00 00 andeq      pc, r0, r0, ror #7
000000DC: e0 f3 00 00 andeq      pc, r0, r0, ror #7
000000E0: 00 00 00 00 andeq      r0, r0, r0
000000E4: 10 40 2d e9 push       {r4, lr}
000000E8: 2c 40 9f e5 ldr        r4, [pc, #0x2c] ; [0x0000011C]=0x00010000; relocated pointer -> plugin+0x00010000
000000EC: 00 30 d4 e5 ldrb       r3, [r4]
000000F0: 00 00 53 e3 cmp        r3, #0
000000F4: 06 00 00 1a bne        #0x114
000000F8: e0 ff ff eb bl         #0x80
000000FC: 1c 30 9f e5 ldr        r3, [pc, #0x1c] ; [0x00000120]=0x00000000; GOT/relocation -> __deregister_frame_info
00000100: 00 00 53 e3 cmp        r3, #0
00000104: 18 00 9f 15 ldrne      r0, [pc, #0x18] ; [0x00000124]=0x0000C1D8; relocated pointer -> plugin+0x0000C1D8
00000108: 7a 1d 00 1b blne       #0x76f8 ; __deregister_frame_info@plt
0000010C: 01 30 a0 e3 mov        r3, #1
00000110: 00 30 c4 e5 strb       r3, [r4]
00000114: 10 40 bd e8 pop        {r4, lr}
00000118: 1e ff 2f e1 bx         lr
0000011C: 00 00 01 00 andeq      r0, r1, r0
00000120: 00 00 00 00 andeq      r0, r0, r0
00000124: d8 c1 00 00 ldrdeq     ip, sp, [r0], -r8
00000128: 20 30 9f e5 ldr        r3, [pc, #0x20] ; [0x00000150]=0x00000000; GOT/relocation -> __register_frame_info
0000012C: 00 00 53 e3 cmp        r3, #0
00000130: 05 00 00 0a beq        #0x14c
00000134: 10 40 2d e9 push       {r4, lr}
00000138: 14 10 9f e5 ldr        r1, [pc, #0x14] ; [0x00000154]=0x00010004; relocated pointer -> plugin+0x00010004
0000013C: 14 00 9f e5 ldr        r0, [pc, #0x14] ; [0x00000158]=0x0000C1D8; relocated pointer -> plugin+0x0000C1D8
00000140: 90 1d 00 eb bl         #0x7788 ; __register_frame_info@plt
00000144: 10 40 bd e8 pop        {r4, lr}
00000148: d7 ff ff ea b          #0xac
0000014C: d6 ff ff ea b          #0xac
00000150: 00 00 00 00 andeq      r0, r0, r0
00000154: 04 00 01 00 andeq      r0, r1, r4
00000158: d8 c1 00 00 ldrdeq     ip, sp, [r0], -r8
0000015C: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00000160: 10 b0 8d e2 add        fp, sp, #0x10
00000164: 38 d0 4d e2 sub        sp, sp, #0x38
00000168: 00 c0 92 e5 ldr        ip, [r2]
0000016C: 08 40 92 e9 ldmib      r2, {r3, lr}
00000170: 0c 40 92 e5 ldr        r4, [r2, #0xc]
00000174: 10 20 92 e5 ldr        r2, [r2, #0x10]
00000178: 60 00 92 e8 ldm        r2, {r5, r6}
0000017C: 08 20 92 e5 ldr        r2, [r2, #8]
00000180: 2c 00 8d e5 str        r0, [sp, #0x2c]
00000184: 03 00 a0 e3 mov        r0, #3
00000188: 20 00 8d e5 str        r0, [sp, #0x20]
0000018C: 00 00 a0 e3 mov        r0, #0
00000190: 14 00 8d e5 str        r0, [sp, #0x14]
00000194: 08 00 8d e5 str        r0, [sp, #8]
00000198: 01 00 a0 e3 mov        r0, #1
0000019C: 00 00 8d e5 str        r0, [sp]
000001A0: 11 00 4b e2 sub        r0, fp, #0x11
000001A4: 30 10 8d e5 str        r1, [sp, #0x30]
000001A8: 0d 10 a0 e1 mov        r1, sp
000001AC: 28 30 8d e5 str        r3, [sp, #0x28]
000001B0: 24 c0 8d e5 str        ip, [sp, #0x24]
000001B4: 1c 60 8d e5 str        r6, [sp, #0x1c]
000001B8: 18 50 8d e5 str        r5, [sp, #0x18]
000001BC: 10 40 8d e5 str        r4, [sp, #0x10]
000001C0: 0c e0 8d e5 str        lr, [sp, #0xc]
000001C4: 04 20 8d e5 str        r2, [sp, #4]
000001C8: 89 15 00 eb bl         #0x57f4
000001CC: 10 d0 4b e2 sub        sp, fp, #0x10
000001D0: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
000001D4: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
000001D8: 18 b0 8d e2 add        fp, sp, #0x18
000001DC: 10 d0 4d e2 sub        sp, sp, #0x10
000001E0: 00 70 a0 e1 mov        r7, r0
000001E4: 9c 00 9f e5 ldr        r0, [pc, #0x9c] ; [0x00000288]=0x000170A4
000001E8: 03 50 a0 e1 mov        r5, r3
000001EC: 02 60 a0 e1 mov        r6, r2
000001F0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0001729C; BSS+0x0000729C
000001F4: 01 80 a0 e1 mov        r8, r1
000001F8: 04 40 90 e5 ldr        r4, [r0, #4]
000001FC: 2b 1d 00 eb bl         #0x76b0 ; forge_hook_getContext@plt
00000200: 08 00 9b e5 ldr        r0, [fp, #8]
00000204: 06 20 a0 e1 mov        r2, r6
00000208: 10 10 9b e5 ldr        r1, [fp, #0x10]
0000020C: 05 30 a0 e1 mov        r3, r5
00000210: 0c 90 9b e5 ldr        sb, [fp, #0xc]
00000214: 01 02 8d e8 stm        sp, {r0, sb}
00000218: 07 00 a0 e1 mov        r0, r7
0000021C: 08 10 8d e5 str        r1, [sp, #8]
00000220: 08 10 a0 e1 mov        r1, r8
00000224: 34 ff 2f e1 blx        r4
00000228: 01 08 59 e3 cmp        sb, #0x10000
0000022C: 0e 00 00 3a blo        #0x26c
00000230: 03 10 19 e2 ands       r1, sb, #3
00000234: 0c 00 00 1a bne        #0x26c
00000238: 4c 20 9f e5 ldr        r2, [pc, #0x4c] ; [0x0000028C]=0x00013790
0000023C: 00 30 99 e5 ldr        r3, [sb]
00000240: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000139D8; BSS+0x000039D8
00000244: c0 70 92 e5 ldr        r7, [r2, #0xc0]
00000248: 00 00 57 e3 cmp        r7, #0
0000024C: 06 00 00 0a beq        #0x26c
00000250: 01 10 47 e2 sub        r1, r7, #1
00000254: 08 00 57 e3 cmp        r7, #8
00000258: 05 00 00 8a bhi        #0x274
0000025C: 81 10 81 e0 add        r1, r1, r1, lsl #1
00000260: 81 11 b2 e7 ldr        r1, [r2, r1, lsl #3]!
00000264: 08 00 51 e1 cmp        r1, r8
00000268: 14 30 82 05 streq      r3, [r2, #0x14]
0000026C: 18 d0 4b e2 sub        sp, fp, #0x18
00000270: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
00000274: 14 20 9f e5 ldr        r2, [pc, #0x14] ; [0x00000290]=0x0000CE08
00000278: 01 00 a0 e1 mov        r0, r1
0000027C: 08 10 a0 e3 mov        r1, #8
00000280: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D090; relocated pointer -> plugin+0x00008018
00000284: fa 1a 00 eb bl         #0x6e74
00000288: a4 70 01 00 andeq      r7, r1, r4, lsr #1
0000028C: 90 37 01 00 muleq      r1, r0, r7
00000290: 08 ce 00 00 andeq      ip, r0, r8, lsl #28
00000294: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00000298: 10 b0 8d e2 add        fp, sp, #0x10
0000029C: 98 d0 4d e2 sub        sp, sp, #0x98
000002A0: 04 10 8d e5 str        r1, [sp, #4]
000002A4: 00 10 d2 e5 ldrb       r1, [r2]
000002A8: 00 00 8d e5 str        r0, [sp]
000002AC: 00 00 51 e3 cmp        r1, #0
000002B0: 2e 00 00 0a beq        #0x370
000002B4: 01 00 d2 e5 ldrb       r0, [r2, #1]
000002B8: 00 00 50 e3 cmp        r0, #0
000002BC: 2d 00 00 0a beq        #0x378
000002C0: 02 00 d2 e5 ldrb       r0, [r2, #2]
000002C4: 00 00 50 e3 cmp        r0, #0
000002C8: 2c 00 00 0a beq        #0x380
000002CC: 03 00 d2 e5 ldrb       r0, [r2, #3]
000002D0: 00 00 50 e3 cmp        r0, #0
000002D4: 2b 00 00 0a beq        #0x388
000002D8: 04 00 d2 e5 ldrb       r0, [r2, #4]
000002DC: 00 00 50 e3 cmp        r0, #0
000002E0: 2a 00 00 0a beq        #0x390
000002E4: 05 00 d2 e5 ldrb       r0, [r2, #5]
000002E8: 00 00 50 e3 cmp        r0, #0
000002EC: 29 00 00 0a beq        #0x398
000002F0: 06 00 d2 e5 ldrb       r0, [r2, #6]
000002F4: 00 00 50 e3 cmp        r0, #0
000002F8: 28 00 00 0a beq        #0x3a0
000002FC: 07 00 d2 e5 ldrb       r0, [r2, #7]
00000300: 00 00 50 e3 cmp        r0, #0
00000304: 27 00 00 0a beq        #0x3a8
00000308: 08 00 d2 e5 ldrb       r0, [r2, #8]
0000030C: 00 00 50 e3 cmp        r0, #0
00000310: 26 00 00 0a beq        #0x3b0
00000314: 09 00 d2 e5 ldrb       r0, [r2, #9]
00000318: 00 00 50 e3 cmp        r0, #0
0000031C: 25 00 00 0a beq        #0x3b8
00000320: 0a 00 d2 e5 ldrb       r0, [r2, #0xa]
00000324: 00 00 50 e3 cmp        r0, #0
00000328: 24 00 00 0a beq        #0x3c0
0000032C: 0b 00 d2 e5 ldrb       r0, [r2, #0xb]
00000330: 00 00 50 e3 cmp        r0, #0
00000334: 23 00 00 0a beq        #0x3c8
00000338: 0c 00 d2 e5 ldrb       r0, [r2, #0xc]
0000033C: 00 00 50 e3 cmp        r0, #0
00000340: 22 00 00 0a beq        #0x3d0
00000344: 0d 00 d2 e5 ldrb       r0, [r2, #0xd]
00000348: 00 00 50 e3 cmp        r0, #0
0000034C: 21 00 00 0a beq        #0x3d8
00000350: 0e 00 d2 e5 ldrb       r0, [r2, #0xe]
00000354: 00 00 50 e3 cmp        r0, #0
00000358: 20 00 00 0a beq        #0x3e0
0000035C: 0f 00 d2 e5 ldrb       r0, [r2, #0xf]
00000360: 08 30 a0 e3 mov        r3, #8
00000364: 00 00 50 e3 cmp        r0, #0
00000368: 0f 30 00 03 movweq     r3, #0xf
0000036C: 1c 00 00 ea b          #0x3e4
00000370: 00 30 a0 e3 mov        r3, #0
00000374: 1a 00 00 ea b          #0x3e4
00000378: 01 30 a0 e3 mov        r3, #1
0000037C: 18 00 00 ea b          #0x3e4
00000380: 02 30 a0 e3 mov        r3, #2
00000384: 16 00 00 ea b          #0x3e4
00000388: 03 30 a0 e3 mov        r3, #3
0000038C: 14 00 00 ea b          #0x3e4
00000390: 04 30 a0 e3 mov        r3, #4
00000394: 12 00 00 ea b          #0x3e4
00000398: 05 30 a0 e3 mov        r3, #5
0000039C: 10 00 00 ea b          #0x3e4
000003A0: 06 30 a0 e3 mov        r3, #6
000003A4: 0e 00 00 ea b          #0x3e4
000003A8: 07 30 a0 e3 mov        r3, #7
000003AC: 0c 00 00 ea b          #0x3e4
000003B0: 08 30 a0 e3 mov        r3, #8
000003B4: 0a 00 00 ea b          #0x3e4
000003B8: 09 30 a0 e3 mov        r3, #9
000003BC: 08 00 00 ea b          #0x3e4
000003C0: 0a 30 a0 e3 mov        r3, #0xa
000003C4: 06 00 00 ea b          #0x3e4
000003C8: 0b 30 a0 e3 mov        r3, #0xb
000003CC: 04 00 00 ea b          #0x3e4
000003D0: 0c 30 a0 e3 mov        r3, #0xc
000003D4: 02 00 00 ea b          #0x3e4
000003D8: 0d 30 a0 e3 mov        r3, #0xd
000003DC: 00 00 00 ea b          #0x3e4
000003E0: 0e 30 a0 e3 mov        r3, #0xe
000003E4: 48 01 9f e5 ldr        r0, [pc, #0x148] ; [0x00000534]=0x0000F064
000003E8: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
000003EC: 00 00 90 e5 ldr        r0, [r0]
000003F0: 02 00 50 e3 cmp        r0, #2
000003F4: 4c 00 00 9a bls        #0x52c
000003F8: 10 40 8d e2 add        r4, sp, #0x10
000003FC: 02 10 a0 e1 mov        r1, r2
00000400: 02 50 a0 e1 mov        r5, r2
00000404: 03 20 a0 e1 mov        r2, r3
00000408: 04 00 a0 e1 mov        r0, r4
0000040C: db 19 00 eb bl         #0x6b80
00000410: 10 10 9d e5 ldr        r1, [sp, #0x10]
00000414: 14 20 9d e5 ldr        r2, [sp, #0x14]
00000418: 18 00 9d e5 ldr        r0, [sp, #0x18]
0000041C: 00 00 51 e3 cmp        r1, #0
00000420: 10 61 9f e5 ldr        r6, [pc, #0x110] ; [0x00000538]=0x00008EAA
00000424: 01 00 00 13 movwne     r0, #1
00000428: 0c 31 9f e5 ldr        r3, [pc, #0x10c] ; [0x0000053C]=0x00002C30
0000042C: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x000092DE
00000430: 08 c1 9f e5 ldr        ip, [pc, #0x108] ; [0x00000540]=0x00008E7F
00000434: 02 60 a0 01 moveq      r6, r2
00000438: 04 e1 9f e5 ldr        lr, [pc, #0x104] ; [0x00000544]=0x00008D13
0000043C: 04 11 9f e5 ldr        r1, [pc, #0x104] ; [0x00000548]=0x00007BFE
00000440: 07 20 85 e2 add        r2, r5, #7
00000444: 08 60 8d e5 str        r6, [sp, #8]
00000448: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00003080
0000044C: 0c 00 8d e5 str        r0, [sp, #0xc]
00000450: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00008056; 'src/lang.rs'
00000454: f0 00 9f e5 ldr        r0, [pc, #0xf0] ; [0x0000054C]=0x0000EFFC
00000458: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x000092DF
0000045C: 0e e0 8f e0 add        lr, pc, lr ; plugin+0x00009177; 'ff14_damage_text::lang[ff14dmg] language: console language call failed'
00000460: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F464]=0x00006AA4; relocated pointer -> plugin+0x00006AA4
00000464: 58 20 8d e5 str        r2, [sp, #0x58]
00000468: 06 20 85 e2 add        r2, r5, #6
0000046C: 50 20 8d e5 str        r2, [sp, #0x50]
00000470: 05 20 85 e2 add        r2, r5, #5
00000474: 5c 00 8d e5 str        r0, [sp, #0x5c]
00000478: 54 00 8d e5 str        r0, [sp, #0x54]
0000047C: 4c 00 8d e5 str        r0, [sp, #0x4c]
00000480: 44 00 8d e5 str        r0, [sp, #0x44]
00000484: 3c 00 8d e5 str        r0, [sp, #0x3c]
00000488: 34 00 8d e5 str        r0, [sp, #0x34]
0000048C: 2c 00 8d e5 str        r0, [sp, #0x2c]
00000490: 24 00 8d e5 str        r0, [sp, #0x24]
00000494: 08 00 8d e2 add        r0, sp, #8
00000498: 48 20 8d e5 str        r2, [sp, #0x48]
0000049C: 04 20 85 e2 add        r2, r5, #4
000004A0: 18 00 8d e5 str        r0, [sp, #0x18]
000004A4: 0d 00 a0 e1 mov        r0, sp
000004A8: 40 20 8d e5 str        r2, [sp, #0x40]
000004AC: 03 20 85 e2 add        r2, r5, #3
000004B0: 10 00 8d e5 str        r0, [sp, #0x10]
000004B4: 16 00 a0 e3 mov        r0, #0x16
000004B8: 38 20 8d e5 str        r2, [sp, #0x38]
000004BC: 02 20 85 e2 add        r2, r5, #2
000004C0: 20 00 0b e5 str        r0, [fp, #-0x20]
000004C4: 38 00 0b e5 str        r0, [fp, #-0x38]
000004C8: 52 00 a0 e3 mov        r0, #0x52
000004CC: 30 20 8d e5 str        r2, [sp, #0x30]
000004D0: 01 20 85 e2 add        r2, r5, #1
000004D4: 30 10 0b e5 str        r1, [fp, #-0x30]
000004D8: 00 10 a0 e3 mov        r1, #0
000004DC: 44 00 0b e5 str        r0, [fp, #-0x44]
000004E0: 01 00 a0 e3 mov        r0, #1
000004E4: 28 20 8d e5 str        r2, [sp, #0x28]
000004E8: 03 20 a0 e3 mov        r2, #3
000004EC: 48 00 0b e5 str        r0, [fp, #-0x48]
000004F0: 11 00 4b e2 sub        r0, fp, #0x11
000004F4: 34 10 0b e5 str        r1, [fp, #-0x34]
000004F8: 40 10 0b e5 str        r1, [fp, #-0x40]
000004FC: 48 10 4b e2 sub        r1, fp, #0x48
00000500: 28 20 0b e5 str        r2, [fp, #-0x28]
00000504: 0b 20 a0 e3 mov        r2, #0xb
00000508: 20 50 8d e5 str        r5, [sp, #0x20]
0000050C: 1c 30 8d e5 str        r3, [sp, #0x1c]
00000510: 14 30 8d e5 str        r3, [sp, #0x14]
00000514: 18 40 0b e5 str        r4, [fp, #-0x18]
00000518: 1c c0 0b e5 str        ip, [fp, #-0x1c]
0000051C: 24 e0 0b e5 str        lr, [fp, #-0x24]
00000520: 2c 20 0b e5 str        r2, [fp, #-0x2c]
00000524: 3c e0 0b e5 str        lr, [fp, #-0x3c]
00000528: b1 14 00 eb bl         #0x57f4
0000052C: 10 d0 4b e2 sub        sp, fp, #0x10
00000530: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00000534: 64 f0 00 00 andeq      pc, r0, r4, rrx
00000538: aa 8e 00 00 andeq      r8, r0, sl, lsr #29
0000053C: 30 2c 00 00 andeq      r2, r0, r0, lsr ip
00000540: 7f 8e 00 00 andeq      r8, r0, pc, ror lr
00000544: 13 8d 00 00 andeq      r8, r0, r3, lsl sp
00000548: fe 7b 00 00 strdeq     r7, r8, [r0], -lr
0000054C: fc ef 00 00 strdeq     lr, pc, [r0], -ip
00000550: f0 48 2d e9 push       {r4, r5, r6, r7, fp, lr}
00000554: 10 b0 8d e2 add        fp, sp, #0x10
00000558: 25 33 02 e3 movw       r3, #0x2325
0000055C: 6c 20 d0 e5 ldrb       r2, [r0, #0x6c]
00000560: 22 34 48 e3 movt       r3, #0x8422 ; constant=0x84222325
00000564: 57 50 d0 e5 ldrb       r5, [r0, #0x57]
00000568: 03 30 22 e0 eor        r3, r2, r3
0000056C: b3 21 00 e3 movw       r2, #0x1b3
00000570: e4 4c 09 e3 movw       r4, #0x9ce4
00000574: 50 70 90 e5 ldr        r7, [r0, #0x50]
00000578: 93 c2 8e e0 umull      ip, lr, r3, r2
0000057C: 83 30 63 e0 rsb        r3, r3, r3, lsl #1
00000580: f2 4b 4c e3 movt       r4, #0xcbf2 ; constant=0xCBF29CE4
00000584: 05 50 2c e0 eor        r5, ip, r5
00000588: 03 34 8e e1 orr        r3, lr, r3, lsl #8
0000058C: 94 32 2e e0 mla        lr, r4, r2, r3
00000590: 9c 40 90 e5 ldr        r4, [r0, #0x9c]
00000594: 95 c2 83 e0 umull      ip, r3, r5, r2
00000598: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
0000059C: 05 34 83 e0 add        r3, r3, r5, lsl #8
000005A0: 74 50 ef e6 uxtb       r5, r4
000005A4: 05 50 2c e0 eor        r5, ip, r5
000005A8: 9e 32 2e e0 mla        lr, lr, r2, r3
000005AC: 54 44 e7 e7 ubfx       r4, r4, #8, #8
000005B0: 95 c2 83 e0 umull      ip, r3, r5, r2
000005B4: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
000005B8: 05 34 83 e0 add        r3, r3, r5, lsl #8
000005BC: 04 50 2c e0 eor        r5, ip, r4
000005C0: 9e 32 2e e0 mla        lr, lr, r2, r3
000005C4: a4 40 90 e5 ldr        r4, [r0, #0xa4]
000005C8: 95 c2 83 e0 umull      ip, r3, r5, r2
000005CC: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
000005D0: 05 34 83 e0 add        r3, r3, r5, lsl #8
000005D4: 54 58 e7 e7 ubfx       r5, r4, #0x10, #8
000005D8: 05 50 2c e0 eor        r5, ip, r5
000005DC: 9e 32 2e e0 mla        lr, lr, r2, r3
000005E0: 95 c2 83 e0 umull      ip, r3, r5, r2
000005E4: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
000005E8: 05 34 83 e0 add        r3, r3, r5, lsl #8
000005EC: 24 5c 2c e0 eor        r5, ip, r4, lsr #24
000005F0: 9e 32 2e e0 mla        lr, lr, r2, r3
000005F4: a8 40 90 e5 ldr        r4, [r0, #0xa8]
000005F8: 95 c2 83 e0 umull      ip, r3, r5, r2
000005FC: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
00000600: 05 34 83 e0 add        r3, r3, r5, lsl #8
00000604: 74 50 ef e6 uxtb       r5, r4
00000608: 05 50 2c e0 eor        r5, ip, r5
0000060C: 9e 32 2e e0 mla        lr, lr, r2, r3
00000610: 54 44 e7 e7 ubfx       r4, r4, #8, #8
00000614: 95 c2 83 e0 umull      ip, r3, r5, r2
00000618: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
0000061C: 05 34 83 e0 add        r3, r3, r5, lsl #8
00000620: 04 50 2c e0 eor        r5, ip, r4
00000624: 9e 32 2e e0 mla        lr, lr, r2, r3
00000628: 40 40 90 e5 ldr        r4, [r0, #0x40]
0000062C: 95 c2 83 e0 umull      ip, r3, r5, r2
00000630: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
00000634: 05 34 83 e0 add        r3, r3, r5, lsl #8
00000638: 74 50 ef e6 uxtb       r5, r4
0000063C: 05 50 2c e0 eor        r5, ip, r5
00000640: 9e 32 2e e0 mla        lr, lr, r2, r3
00000644: 95 32 86 e0 umull      r3, r6, r5, r2
00000648: 85 50 65 e0 rsb        r5, r5, r5, lsl #1
0000064C: 05 64 86 e0 add        r6, r6, r5, lsl #8
00000650: 54 54 e7 e7 ubfx       r5, r4, #8, #8
00000654: 05 30 23 e0 eor        r3, r3, r5
00000658: 9e 62 26 e0 mla        r6, lr, r2, r6
0000065C: 93 52 84 e0 umull      r5, r4, r3, r2
00000660: 83 30 63 e0 rsb        r3, r3, r3, lsl #1
00000664: 03 34 84 e0 add        r3, r4, r3, lsl #8
00000668: 57 48 e7 e7 ubfx       r4, r7, #0x10, #8
0000066C: 96 32 23 e0 mla        r3, r6, r2, r3
00000670: 04 60 25 e0 eor        r6, r5, r4
00000674: 96 52 84 e0 umull      r5, r4, r6, r2
00000678: 86 60 66 e0 rsb        r6, r6, r6, lsl #1
0000067C: 27 7c 25 e0 eor        r7, r5, r7, lsr #24
00000680: 06 64 84 e0 add        r6, r4, r6, lsl #8
00000684: 93 62 23 e0 mla        r3, r3, r2, r6
00000688: 94 40 90 e5 ldr        r4, [r0, #0x94]
0000068C: 98 00 90 e5 ldr        r0, [r0, #0x98]
00000690: 97 62 85 e0 umull      r6, r5, r7, r2
00000694: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
00000698: 58 c2 9f e5 ldr        ip, [pc, #0x258] ; [0x000008F8]=0x0000CA2C
0000069C: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x0000D0D0; relocated pointer -> plugin+0x000094FC
000006A0: 07 74 85 e0 add        r7, r5, r7, lsl #8
000006A4: 74 50 ef e6 uxtb       r5, r4
000006A8: 93 72 23 e0 mla        r3, r3, r2, r7
000006AC: 05 70 26 e0 eor        r7, r6, r5
000006B0: 97 62 85 e0 umull      r6, r5, r7, r2
000006B4: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
000006B8: 07 74 85 e0 add        r7, r5, r7, lsl #8
000006BC: 54 54 e7 e7 ubfx       r5, r4, #8, #8
000006C0: 93 72 23 e0 mla        r3, r3, r2, r7
000006C4: 05 70 26 e0 eor        r7, r6, r5
000006C8: 97 62 85 e0 umull      r6, r5, r7, r2
000006CC: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
000006D0: 07 74 85 e0 add        r7, r5, r7, lsl #8
000006D4: 54 58 e7 e7 ubfx       r5, r4, #0x10, #8
000006D8: 93 72 23 e0 mla        r3, r3, r2, r7
000006DC: 05 70 26 e0 eor        r7, r6, r5
000006E0: 97 62 85 e0 umull      r6, r5, r7, r2
000006E4: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
000006E8: 07 74 85 e0 add        r7, r5, r7, lsl #8
000006EC: 93 72 23 e0 mla        r3, r3, r2, r7
000006F0: 24 7c 26 e0 eor        r7, r6, r4, lsr #24
000006F4: 97 62 85 e0 umull      r6, r5, r7, r2
000006F8: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
000006FC: 07 74 85 e0 add        r7, r5, r7, lsl #8
00000700: 70 50 ef e6 uxtb       r5, r0
00000704: 93 72 23 e0 mla        r3, r3, r2, r7
00000708: 05 70 26 e0 eor        r7, r6, r5
0000070C: 97 62 85 e0 umull      r6, r5, r7, r2
00000710: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
00000714: 07 74 85 e0 add        r7, r5, r7, lsl #8
00000718: 50 54 e7 e7 ubfx       r5, r0, #8, #8
0000071C: 93 72 23 e0 mla        r3, r3, r2, r7
00000720: 05 70 26 e0 eor        r7, r6, r5
00000724: 97 62 85 e0 umull      r6, r5, r7, r2
00000728: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
0000072C: 07 74 85 e0 add        r7, r5, r7, lsl #8
00000730: 50 58 e7 e7 ubfx       r5, r0, #0x10, #8
00000734: 93 72 23 e0 mla        r3, r3, r2, r7
00000738: 05 70 26 e0 eor        r7, r6, r5
0000073C: 97 62 85 e0 umull      r6, r5, r7, r2
00000740: 87 70 67 e0 rsb        r7, r7, r7, lsl #1
00000744: 20 0c 26 e0 eor        r0, r6, r0, lsr #24
00000748: 07 74 85 e0 add        r7, r5, r7, lsl #8
0000074C: 93 72 27 e0 mla        r7, r3, r2, r7
00000750: 90 32 86 e0 umull      r3, r6, r0, r2
00000754: 80 00 60 e0 rsb        r0, r0, r0, lsl #1
00000758: 00 04 86 e0 add        r0, r6, r0, lsl #8
0000075C: fe 69 09 e3 movw       r6, #0x99fe
00000760: 97 02 20 e0 mla        r0, r7, r2, r0
00000764: 02 7e 02 e3 movw       r7, #0x2e02
00000768: 51 6f 44 e3 movt       r6, #0x4f51 ; constant=0x4F5199FE
0000076C: 7d 78 48 e3 movt       r7, #0x887d ; constant=0x887D2E02
00000770: 06 60 53 e0 subs       r6, r3, r6
00000774: b5 20 a0 e3 mov        r2, #0xb5
00000778: 07 70 d0 e0 sbcs       r7, r0, r7
0000077C: 00 20 00 33 movwlo     r2, #0
00000780: 5a 70 82 e2 add        r7, r2, #0x5a
00000784: 87 60 87 e0 add        r6, r7, r7, lsl #1
00000788: 86 61 8c e0 add        r6, ip, r6, lsl #3
0000078C: d8 40 c6 e1 ldrd       r4, r5, [r6, #8]
00000790: 04 60 53 e0 subs       r6, r3, r4
00000794: 05 60 d0 e0 sbcs       r6, r0, r5
00000798: 07 20 a0 21 movhs      r2, r7
0000079C: 82 70 82 e0 add        r7, r2, r2, lsl #1
000007A0: 87 71 8c e0 add        r7, ip, r7, lsl #3
000007A4: 40 64 97 e5 ldr        r6, [r7, #0x440]
000007A8: 44 74 97 e5 ldr        r7, [r7, #0x444]
000007AC: 06 60 53 e0 subs       r6, r3, r6
000007B0: 07 70 d0 e0 sbcs       r7, r0, r7
000007B4: 2d 20 82 22 addhs      r2, r2, #0x2d
000007B8: 82 70 82 e0 add        r7, r2, r2, lsl #1
000007BC: 87 71 8c e0 add        r7, ip, r7, lsl #3
000007C0: 30 62 97 e5 ldr        r6, [r7, #0x230]
000007C4: 34 72 97 e5 ldr        r7, [r7, #0x234]
000007C8: 06 60 53 e0 subs       r6, r3, r6
000007CC: 07 70 d0 e0 sbcs       r7, r0, r7
000007D0: 17 20 82 22 addhs      r2, r2, #0x17
000007D4: 82 70 82 e0 add        r7, r2, r2, lsl #1
000007D8: 87 71 8c e0 add        r7, ip, r7, lsl #3
000007DC: 10 61 97 e5 ldr        r6, [r7, #0x110]
000007E0: 14 71 97 e5 ldr        r7, [r7, #0x114]
000007E4: 06 60 53 e0 subs       r6, r3, r6
000007E8: 07 70 d0 e0 sbcs       r7, r0, r7
000007EC: 0b 20 82 22 addhs      r2, r2, #0xb
000007F0: 82 70 82 e0 add        r7, r2, r2, lsl #1
000007F4: 87 71 8c e0 add        r7, ip, r7, lsl #3
000007F8: d8 49 c7 e1 ldrd       r4, r5, [r7, #0x98]
000007FC: 04 70 53 e0 subs       r7, r3, r4
00000800: 05 70 d0 e0 sbcs       r7, r0, r5
00000804: 06 20 82 22 addhs      r2, r2, #6
00000808: 82 70 82 e0 add        r7, r2, r2, lsl #1
0000080C: 87 71 8c e0 add        r7, ip, r7, lsl #3
00000810: d0 45 c7 e1 ldrd       r4, r5, [r7, #0x50]
00000814: 04 70 53 e0 subs       r7, r3, r4
00000818: 05 70 d0 e0 sbcs       r7, r0, r5
0000081C: 03 20 82 22 addhs      r2, r2, #3
00000820: 82 70 82 e0 add        r7, r2, r2, lsl #1
00000824: 87 71 8c e0 add        r7, ip, r7, lsl #3
00000828: d0 42 c7 e1 ldrd       r4, r5, [r7, #0x20]
0000082C: 04 70 53 e0 subs       r7, r3, r4
00000830: 05 70 d0 e0 sbcs       r7, r0, r5
00000834: 01 20 82 22 addhs      r2, r2, #1
00000838: 82 70 82 e0 add        r7, r2, r2, lsl #1
0000083C: 87 71 8c e0 add        r7, ip, r7, lsl #3
00000840: d0 42 c7 e1 ldrd       r4, r5, [r7, #0x20]
00000844: 04 70 53 e0 subs       r7, r3, r4
00000848: 05 70 d0 e0 sbcs       r7, r0, r5
0000084C: 01 20 82 22 addhs      r2, r2, #1
00000850: 82 70 82 e0 add        r7, r2, r2, lsl #1
00000854: 87 71 8c e0 add        r7, ip, r7, lsl #3
00000858: d8 40 c7 e1 ldrd       r4, r5, [r7, #8]
0000085C: 03 70 54 e0 subs       r7, r4, r3
00000860: 03 30 24 e0 eor        r3, r4, r3
00000864: 00 70 d5 e0 sbcs       r7, r5, r0
00000868: 00 00 25 e0 eor        r0, r5, r0
0000086C: 01 20 82 32 addlo      r2, r2, #1
00000870: 00 00 93 e1 orrs       r0, r3, r0
00000874: 0a 00 00 1a bne        #0x8a4
00000878: a2 00 a0 e1 lsr        r0, r2, #1
0000087C: 00 00 51 e3 cmp        r1, #0
00000880: 09 00 00 0a beq        #0x8ac
00000884: b5 00 50 e3 cmp        r0, #0xb5
00000888: 10 00 00 2a bhs        #0x8d0
0000088C: 82 00 82 e0 add        r0, r2, r2, lsl #1
00000890: 80 01 8c e0 add        r0, ip, r0, lsl #3
00000894: 04 10 80 e2 add        r1, r0, #4
00000898: 00 10 91 e5 ldr        r1, [r1]
0000089C: 00 00 90 e5 ldr        r0, [r0]
000008A0: f0 88 bd e8 pop        {r4, r5, r6, r7, fp, pc}
000008A4: 00 00 a0 e3 mov        r0, #0
000008A8: f0 88 bd e8 pop        {r4, r5, r6, r7, fp, pc}
000008AC: b5 00 50 e3 cmp        r0, #0xb5
000008B0: 0b 00 00 2a bhs        #0x8e4
000008B4: 82 00 82 e0 add        r0, r2, r2, lsl #1
000008B8: 80 01 8c e0 add        r0, ip, r0, lsl #3
000008BC: 14 10 80 e2 add        r1, r0, #0x14
000008C0: 10 00 80 e2 add        r0, r0, #0x10
000008C4: 00 10 91 e5 ldr        r1, [r1]
000008C8: 00 00 90 e5 ldr        r0, [r0]
000008CC: f0 88 bd e8 pop        {r4, r5, r6, r7, fp, pc}
000008D0: 28 20 9f e5 ldr        r2, [pc, #0x28] ; [0x00000900]=0x0000C734
000008D4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D010; relocated pointer -> plugin+0x00008000
000008D8: 6a 01 00 e3 movw       r0, #0x16a
000008DC: 6a 11 00 e3 movw       r1, #0x16a
000008E0: 63 19 00 eb bl         #0x6e74
000008E4: 10 20 9f e5 ldr        r2, [pc, #0x10] ; [0x000008FC]=0x0000C710
000008E8: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D000; relocated pointer -> plugin+0x00008000
000008EC: 6a 01 00 e3 movw       r0, #0x16a
000008F0: 6a 11 00 e3 movw       r1, #0x16a
000008F4: 5e 19 00 eb bl         #0x6e74
000008F8: 2c ca 00 00 andeq      ip, r0, ip, lsr #20
000008FC: 10 c7 00 00 andeq      ip, r0, r0, lsl r7
00000900: 34 c7 00 00 andeq      ip, r0, r4, lsr r7
00000904: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00000908: 10 b0 8d e2 add        fp, sp, #0x10
0000090C: 28 d0 4d e2 sub        sp, sp, #0x28
00000910: 00 c0 91 e0 adds       ip, r1, r0
00000914: a6 00 00 2a bhs        #0xbb4
00000918: 44 e3 9f e5 ldr        lr, [pc, #0x344] ; [0x00000C64]=0x0000F6F8
0000091C: 0e e0 8f e0 add        lr, pc, lr ; plugin+0x0001001C; BSS+0x0000001C
00000920: 50 10 9e e5 ldr        r1, [lr, #0x50]
00000924: 01 00 50 e1 cmp        r0, r1
00000928: 05 00 00 2a bhs        #0x944
0000092C: 10 30 9e e5 ldr        r3, [lr, #0x10]
00000930: 03 00 51 e1 cmp        r1, r3
00000934: 02 00 00 9a bls        #0x944
00000938: 00 20 a0 e3 mov        r2, #0
0000093C: 03 00 50 e1 cmp        r0, r3
00000940: 86 00 00 2a bhs        #0xb60
00000944: 54 10 9e e5 ldr        r1, [lr, #0x54]
00000948: 01 00 50 e1 cmp        r0, r1
0000094C: 05 00 00 2a bhs        #0x968
00000950: 14 30 9e e5 ldr        r3, [lr, #0x14]
00000954: 03 00 51 e1 cmp        r1, r3
00000958: 02 00 00 9a bls        #0x968
0000095C: 01 20 a0 e3 mov        r2, #1
00000960: 03 00 50 e1 cmp        r0, r3
00000964: 7d 00 00 2a bhs        #0xb60
00000968: 58 10 9e e5 ldr        r1, [lr, #0x58]
0000096C: 01 00 50 e1 cmp        r0, r1
00000970: 05 00 00 2a bhs        #0x98c
00000974: 18 30 9e e5 ldr        r3, [lr, #0x18]
00000978: 03 00 51 e1 cmp        r1, r3
0000097C: 02 00 00 9a bls        #0x98c
00000980: 02 20 a0 e3 mov        r2, #2
00000984: 03 00 50 e1 cmp        r0, r3
00000988: 74 00 00 2a bhs        #0xb60
0000098C: 5c 10 9e e5 ldr        r1, [lr, #0x5c]
00000990: 01 00 50 e1 cmp        r0, r1
00000994: 05 00 00 2a bhs        #0x9b0
00000998: 1c 30 9e e5 ldr        r3, [lr, #0x1c]
0000099C: 03 00 51 e1 cmp        r1, r3
000009A0: 02 00 00 9a bls        #0x9b0
000009A4: 03 20 a0 e3 mov        r2, #3
000009A8: 03 00 50 e1 cmp        r0, r3
000009AC: 6b 00 00 2a bhs        #0xb60
000009B0: 60 10 9e e5 ldr        r1, [lr, #0x60]
000009B4: 01 00 50 e1 cmp        r0, r1
000009B8: 05 00 00 2a bhs        #0x9d4
000009BC: 20 30 9e e5 ldr        r3, [lr, #0x20]
000009C0: 03 00 51 e1 cmp        r1, r3
000009C4: 02 00 00 9a bls        #0x9d4
000009C8: 04 20 a0 e3 mov        r2, #4
000009CC: 03 00 50 e1 cmp        r0, r3
000009D0: 62 00 00 2a bhs        #0xb60
000009D4: 64 10 9e e5 ldr        r1, [lr, #0x64]
000009D8: 01 00 50 e1 cmp        r0, r1
000009DC: 05 00 00 2a bhs        #0x9f8
000009E0: 24 30 9e e5 ldr        r3, [lr, #0x24]
000009E4: 03 00 51 e1 cmp        r1, r3
000009E8: 02 00 00 9a bls        #0x9f8
000009EC: 05 20 a0 e3 mov        r2, #5
000009F0: 03 00 50 e1 cmp        r0, r3
000009F4: 59 00 00 2a bhs        #0xb60
000009F8: 68 10 9e e5 ldr        r1, [lr, #0x68]
000009FC: 01 00 50 e1 cmp        r0, r1
00000A00: 05 00 00 2a bhs        #0xa1c
00000A04: 28 30 9e e5 ldr        r3, [lr, #0x28]
00000A08: 03 00 51 e1 cmp        r1, r3
00000A0C: 02 00 00 9a bls        #0xa1c
00000A10: 06 20 a0 e3 mov        r2, #6
00000A14: 03 00 50 e1 cmp        r0, r3
00000A18: 50 00 00 2a bhs        #0xb60
00000A1C: 6c 10 9e e5 ldr        r1, [lr, #0x6c]
00000A20: 01 00 50 e1 cmp        r0, r1
00000A24: 05 00 00 2a bhs        #0xa40
00000A28: 2c 30 9e e5 ldr        r3, [lr, #0x2c]
00000A2C: 03 00 51 e1 cmp        r1, r3
00000A30: 02 00 00 9a bls        #0xa40
00000A34: 07 20 a0 e3 mov        r2, #7
00000A38: 03 00 50 e1 cmp        r0, r3
00000A3C: 47 00 00 2a bhs        #0xb60
00000A40: 70 10 9e e5 ldr        r1, [lr, #0x70]
00000A44: 01 00 50 e1 cmp        r0, r1
00000A48: 05 00 00 2a bhs        #0xa64
00000A4C: 30 30 9e e5 ldr        r3, [lr, #0x30]
00000A50: 03 00 51 e1 cmp        r1, r3
00000A54: 02 00 00 9a bls        #0xa64
00000A58: 08 20 a0 e3 mov        r2, #8
00000A5C: 03 00 50 e1 cmp        r0, r3
00000A60: 3e 00 00 2a bhs        #0xb60
00000A64: 74 10 9e e5 ldr        r1, [lr, #0x74]
00000A68: 01 00 50 e1 cmp        r0, r1
00000A6C: 05 00 00 2a bhs        #0xa88
00000A70: 34 30 9e e5 ldr        r3, [lr, #0x34]
00000A74: 03 00 51 e1 cmp        r1, r3
00000A78: 02 00 00 9a bls        #0xa88
00000A7C: 09 20 a0 e3 mov        r2, #9
00000A80: 03 00 50 e1 cmp        r0, r3
00000A84: 35 00 00 2a bhs        #0xb60
00000A88: 78 10 9e e5 ldr        r1, [lr, #0x78]
00000A8C: 01 00 50 e1 cmp        r0, r1
00000A90: 05 00 00 2a bhs        #0xaac
00000A94: 38 30 9e e5 ldr        r3, [lr, #0x38]
00000A98: 03 00 51 e1 cmp        r1, r3
00000A9C: 02 00 00 9a bls        #0xaac
00000AA0: 0a 20 a0 e3 mov        r2, #0xa
00000AA4: 03 00 50 e1 cmp        r0, r3
00000AA8: 2c 00 00 2a bhs        #0xb60
00000AAC: 7c 10 9e e5 ldr        r1, [lr, #0x7c]
00000AB0: 01 00 50 e1 cmp        r0, r1
00000AB4: 05 00 00 2a bhs        #0xad0
00000AB8: 3c 30 9e e5 ldr        r3, [lr, #0x3c]
00000ABC: 03 00 51 e1 cmp        r1, r3
00000AC0: 02 00 00 9a bls        #0xad0
00000AC4: 0b 20 a0 e3 mov        r2, #0xb
00000AC8: 03 00 50 e1 cmp        r0, r3
00000ACC: 23 00 00 2a bhs        #0xb60
00000AD0: 80 10 9e e5 ldr        r1, [lr, #0x80]
00000AD4: 01 00 50 e1 cmp        r0, r1
00000AD8: 05 00 00 2a bhs        #0xaf4
00000ADC: 40 30 9e e5 ldr        r3, [lr, #0x40]
00000AE0: 03 00 51 e1 cmp        r1, r3
00000AE4: 02 00 00 9a bls        #0xaf4
00000AE8: 0c 20 a0 e3 mov        r2, #0xc
00000AEC: 03 00 50 e1 cmp        r0, r3
00000AF0: 1a 00 00 2a bhs        #0xb60
00000AF4: 84 10 9e e5 ldr        r1, [lr, #0x84]
00000AF8: 01 00 50 e1 cmp        r0, r1
00000AFC: 05 00 00 2a bhs        #0xb18
00000B00: 44 30 9e e5 ldr        r3, [lr, #0x44]
00000B04: 03 00 51 e1 cmp        r1, r3
00000B08: 02 00 00 9a bls        #0xb18
00000B0C: 0d 20 a0 e3 mov        r2, #0xd
00000B10: 03 00 50 e1 cmp        r0, r3
00000B14: 11 00 00 2a bhs        #0xb60
00000B18: 88 10 9e e5 ldr        r1, [lr, #0x88]
00000B1C: 01 00 50 e1 cmp        r0, r1
00000B20: 05 00 00 2a bhs        #0xb3c
00000B24: 48 30 9e e5 ldr        r3, [lr, #0x48]
00000B28: 03 00 51 e1 cmp        r1, r3
00000B2C: 02 00 00 9a bls        #0xb3c
00000B30: 0e 20 a0 e3 mov        r2, #0xe
00000B34: 03 00 50 e1 cmp        r0, r3
00000B38: 08 00 00 2a bhs        #0xb60
00000B3C: 8c 10 9e e5 ldr        r1, [lr, #0x8c]
00000B40: 01 00 50 e1 cmp        r0, r1
00000B44: 0c 00 00 2a bhs        #0xb7c
00000B48: 4c 30 9e e5 ldr        r3, [lr, #0x4c]
00000B4C: 03 00 51 e1 cmp        r1, r3
00000B50: 09 00 00 9a bls        #0xb7c
00000B54: 0f 20 a0 e3 mov        r2, #0xf
00000B58: 03 00 50 e1 cmp        r0, r3
00000B5C: 06 00 00 3a blo        #0xb7c
00000B60: 02 00 de e7 ldrb       r0, [lr, r2]
00000B64: 00 20 a0 e3 mov        r2, #0
00000B68: 01 00 5c e1 cmp        ip, r1
00000B6C: 01 20 00 93 movwls     r2, #1
00000B70: 00 00 02 e0 and        r0, r2, r0
00000B74: 10 d0 4b e2 sub        sp, fp, #0x10
00000B78: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00000B7C: 50 00 c0 f2 vmov.i32   q8, #0
00000B80: 0d 10 a0 e1 mov        r1, sp
00000B84: 01 20 a0 e1 mov        r2, r1
00000B88: 00 30 a0 e3 mov        r3, #0
00000B8C: 24 30 8d e5 str        r3, [sp, #0x24]
00000B90: cd 0a 42 f4 vst1.64    {d16, d17}, [r2]!
00000B94: cd 0a 42 f4 vst1.64    {d16, d17}, [r2]!
00000B98: 00 30 82 e5 str        r3, [r2]
00000B9C: 00 20 a0 e1 mov        r2, r0
00000BA0: 01 00 a0 e1 mov        r0, r1
00000BA4: 02 40 a0 e1 mov        r4, r2
00000BA8: 06 00 00 ef svc        #6
00000BAC: 00 00 50 e3 cmp        r0, #0
00000BB0: 02 00 00 0a beq        #0xbc0
00000BB4: 00 00 a0 e3 mov        r0, #0
00000BB8: 10 d0 4b e2 sub        sp, fp, #0x10
00000BBC: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00000BC0: 08 00 9d e5 ldr        r0, [sp, #8]
00000BC4: 0c 30 9d e5 ldr        r3, [sp, #0xc]
00000BC8: 03 10 90 e1 orrs       r1, r0, r3
00000BCC: f8 ff ff 0a beq        #0xbb4
00000BD0: 22 00 9d e8 ldm        sp, {r1, r5}
00000BD4: 00 20 91 e0 adds       r2, r1, r0
00000BD8: 10 60 9d e5 ldr        r6, [sp, #0x10]
00000BDC: 03 00 b5 e0 adcs       r0, r5, r3
00000BE0: 00 30 a0 e3 mov        r3, #0
00000BE4: 00 20 e0 13 mvnne      r2, #0
00000BE8: 01 00 56 e3 cmp        r6, #1
00000BEC: 01 30 00 83 movwhi     r3, #1
00000BF0: 02 00 54 e1 cmp        r4, r2
00000BF4: ee ff ff 2a bhs        #0xbb4
00000BF8: 01 00 54 e1 cmp        r4, r1
00000BFC: ec ff ff 3a blo        #0xbb4
00000C00: 00 00 a0 e3 mov        r0, #0
00000C04: 01 00 52 e1 cmp        r2, r1
00000C08: 0f 00 00 9a bls        #0xc4c
00000C0C: 90 00 9e e5 ldr        r0, [lr, #0x90]
00000C10: 18 40 9d e5 ldr        r4, [sp, #0x18]
00000C14: 01 50 80 e2 add        r5, r0, #1
00000C18: 0f 00 50 e3 cmp        r0, #0xf
00000C1C: 0f 50 05 e2 and        r5, r5, #0xf
00000C20: 90 50 8e e5 str        r5, [lr, #0x90]
00000C24: 0a 00 00 8a bhi        #0xc54
00000C28: 03 30 04 e0 and        r3, r4, r3
00000C2C: 00 41 8e e0 add        r4, lr, r0, lsl #2
00000C30: 00 30 ce e7 strb       r3, [lr, r0]
00000C34: 00 00 a0 e3 mov        r0, #0
00000C38: 02 00 5c e1 cmp        ip, r2
00000C3C: 01 00 00 93 movwls     r0, #1
00000C40: 50 20 84 e5 str        r2, [r4, #0x50]
00000C44: 10 10 84 e5 str        r1, [r4, #0x10]
00000C48: 00 00 03 e0 and        r0, r3, r0
00000C4C: 10 d0 4b e2 sub        sp, fp, #0x10
00000C50: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00000C54: 0c 20 9f e5 ldr        r2, [pc, #0xc] ; [0x00000C68]=0x0000C41C
00000C58: 10 10 a0 e3 mov        r1, #0x10
00000C5C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D080; relocated pointer -> plugin+0x00008098
00000C60: 83 18 00 eb bl         #0x6e74
00000C64: f8 f6 00 00 .byte      0xf8, 0xf6, 0x00, 0x00
00000C68: 1c c4 00 00 andeq      ip, r0, ip, lsl r4
00000C6C: f0 4d 2d e9 push       {r4, r5, r6, r7, r8, sl, fp, lr}
00000C70: 18 b0 8d e2 add        fp, sp, #0x18
00000C74: 90 d0 4d e2 sub        sp, sp, #0x90
00000C78: 00 80 a0 e1 mov        r8, r0
00000C7C: f4 01 9f e5 ldr        r0, [pc, #0x1f4] ; [0x00000E78]=0x0000E664
00000C80: f4 61 9f e5 ldr        r6, [pc, #0x1f4] ; [0x00000E7C]=0x0001660C
00000C84: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000F2F0
00000C88: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0001729C; BSS+0x0000729C
00000C8C: 04 70 90 e5 ldr        r7, [r0, #4]
00000C90: 5c 00 96 e5 ldr        r0, [r6, #0x5c]
00000C94: 00 00 50 e3 cmp        r0, #0
00000C98: 32 00 00 0a beq        #0xd68
00000C9C: 00 00 47 e0 sub        r0, r7, r0
00000CA0: 7d 0f 50 e3 cmp        r0, #0x1f4
00000CA4: 2f 00 00 8a bhi        #0xd68
00000CA8: 54 40 86 e2 add        r4, r6, #0x54
00000CAC: 9f 5c 94 e1 lda        r5, [r4]
00000CB0: 01 00 15 e3 tst        r5, #1
00000CB4: 07 00 00 1a bne        #0xcd8
00000CB8: d0 11 9f e5 ldr        r1, [pc, #0x1d0] ; [0x00000E90]=0x00012BEC
00000CBC: 0d 00 a0 e1 mov        r0, sp
00000CC0: 90 20 a0 e3 mov        r2, #0x90
00000CC4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000138B8; BSS+0x000038B8
00000CC8: 41 1a 00 eb bl         #0x75d4
00000CCC: 9f 0c 94 e1 lda        r0, [r4]
00000CD0: 05 00 50 e1 cmp        r0, r5
00000CD4: 20 00 00 0a beq        #0xd5c
00000CD8: 9f 5c 94 e1 lda        r5, [r4]
00000CDC: 01 00 15 e3 tst        r5, #1
00000CE0: 07 00 00 1a bne        #0xd04
00000CE4: a8 11 9f e5 ldr        r1, [pc, #0x1a8] ; [0x00000E94]=0x00012BC0
00000CE8: 0d 00 a0 e1 mov        r0, sp
00000CEC: 90 20 a0 e3 mov        r2, #0x90
00000CF0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000138B8; BSS+0x000038B8
00000CF4: 36 1a 00 eb bl         #0x75d4
00000CF8: 9f 0c 94 e1 lda        r0, [r4]
00000CFC: 05 00 50 e1 cmp        r0, r5
00000D00: 15 00 00 0a beq        #0xd5c
00000D04: 9f 5c 94 e1 lda        r5, [r4]
00000D08: 01 00 15 e3 tst        r5, #1
00000D0C: 07 00 00 1a bne        #0xd30
00000D10: 80 11 9f e5 ldr        r1, [pc, #0x180] ; [0x00000E98]=0x00012B94
00000D14: 0d 00 a0 e1 mov        r0, sp
00000D18: 90 20 a0 e3 mov        r2, #0x90
00000D1C: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000138B8; BSS+0x000038B8
00000D20: 2b 1a 00 eb bl         #0x75d4
00000D24: 9f 0c 94 e1 lda        r0, [r4]
00000D28: 05 00 50 e1 cmp        r0, r5
00000D2C: 0a 00 00 0a beq        #0xd5c
00000D30: 9f 5c 94 e1 lda        r5, [r4]
00000D34: 01 00 15 e3 tst        r5, #1
00000D38: 0a 00 00 1a bne        #0xd68
00000D3C: 58 11 9f e5 ldr        r1, [pc, #0x158] ; [0x00000E9C]=0x00012B68
00000D40: 0d 00 a0 e1 mov        r0, sp
00000D44: 90 20 a0 e3 mov        r2, #0x90
00000D48: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000138B8; BSS+0x000038B8
00000D4C: 20 1a 00 eb bl         #0x75d4
00000D50: 9f 0c 94 e1 lda        r0, [r4]
00000D54: 05 00 50 e1 cmp        r0, r5
00000D58: 02 00 00 1a bne        #0xd68
00000D5C: 00 40 a0 e3 mov        r4, #0
00000D60: 00 00 55 e3 cmp        r5, #0
00000D64: 3a 00 00 1a bne        #0xe54
00000D68: 60 00 96 e5 ldr        r0, [r6, #0x60]
00000D6C: 00 50 a0 e3 mov        r5, #0
00000D70: 00 00 50 e3 cmp        r0, #0
00000D74: 3c 00 00 0a beq        #0xe6c
00000D78: 00 00 47 e0 sub        r0, r7, r0
00000D7C: 7d 0f 50 e3 cmp        r0, #0x1f4
00000D80: 39 00 00 8a bhi        #0xe6c
00000D84: 58 70 86 e2 add        r7, r6, #0x58
00000D88: 9f 6c 97 e1 lda        r6, [r7]
00000D8C: 01 00 16 e3 tst        r6, #1
00000D90: 08 00 00 1a bne        #0xdb8
00000D94: e4 00 9f e5 ldr        r0, [pc, #0xe4] ; [0x00000E80]=0x00012B14
00000D98: 90 20 a0 e3 mov        r2, #0x90
00000D9C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000138B8; BSS+0x000038B8
00000DA0: 90 10 80 e2 add        r1, r0, #0x90
00000DA4: 0d 00 a0 e1 mov        r0, sp
00000DA8: 09 1a 00 eb bl         #0x75d4
00000DAC: 9f 0c 97 e1 lda        r0, [r7]
00000DB0: 06 00 50 e1 cmp        r0, r6
00000DB4: 23 00 00 0a beq        #0xe48
00000DB8: 9f 6c 97 e1 lda        r6, [r7]
00000DBC: 01 00 16 e3 tst        r6, #1
00000DC0: 08 00 00 1a bne        #0xde8
00000DC4: b8 00 9f e5 ldr        r0, [pc, #0xb8] ; [0x00000E84]=0x00012AE4
00000DC8: 90 20 a0 e3 mov        r2, #0x90
00000DCC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000138B8; BSS+0x000038B8
00000DD0: 90 10 80 e2 add        r1, r0, #0x90
00000DD4: 0d 00 a0 e1 mov        r0, sp
00000DD8: fd 19 00 eb bl         #0x75d4
00000DDC: 9f 0c 97 e1 lda        r0, [r7]
00000DE0: 06 00 50 e1 cmp        r0, r6
00000DE4: 17 00 00 0a beq        #0xe48
00000DE8: 9f 6c 97 e1 lda        r6, [r7]
00000DEC: 01 00 16 e3 tst        r6, #1
00000DF0: 08 00 00 1a bne        #0xe18
00000DF4: 8c 00 9f e5 ldr        r0, [pc, #0x8c] ; [0x00000E88]=0x00012AB4
00000DF8: 90 20 a0 e3 mov        r2, #0x90
00000DFC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000138B8; BSS+0x000038B8
00000E00: 90 10 80 e2 add        r1, r0, #0x90
00000E04: 0d 00 a0 e1 mov        r0, sp
00000E08: f1 19 00 eb bl         #0x75d4
00000E0C: 9f 0c 97 e1 lda        r0, [r7]
00000E10: 06 00 50 e1 cmp        r0, r6
00000E14: 0b 00 00 0a beq        #0xe48
00000E18: 9f 6c 97 e1 lda        r6, [r7]
00000E1C: 01 00 16 e3 tst        r6, #1
00000E20: 11 00 00 1a bne        #0xe6c
00000E24: 60 00 9f e5 ldr        r0, [pc, #0x60] ; [0x00000E8C]=0x00012A84
00000E28: 90 20 a0 e3 mov        r2, #0x90
00000E2C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000138B8; BSS+0x000038B8
00000E30: 90 10 80 e2 add        r1, r0, #0x90
00000E34: 0d 00 a0 e1 mov        r0, sp
00000E38: e5 19 00 eb bl         #0x75d4
00000E3C: 9f 0c 97 e1 lda        r0, [r7]
00000E40: 06 00 50 e1 cmp        r0, r6
00000E44: 08 00 00 1a bne        #0xe6c
00000E48: 01 40 a0 e3 mov        r4, #1
00000E4C: 00 00 56 e3 cmp        r6, #0
00000E50: 05 00 00 0a beq        #0xe6c
00000E54: 04 00 88 e2 add        r0, r8, #4
00000E58: 0d 10 a0 e1 mov        r1, sp
00000E5C: 90 20 a0 e3 mov        r2, #0x90
00000E60: 84 19 00 eb bl         #0x7478
00000E64: 01 50 a0 e3 mov        r5, #1
00000E68: 94 40 88 e5 str        r4, [r8, #0x94]
00000E6C: 00 50 88 e5 str        r5, [r8]
00000E70: 18 d0 4b e2 sub        sp, fp, #0x18
00000E74: f0 8d bd e8 pop        {r4, r5, r6, r7, r8, sl, fp, pc}
00000E78: 64 e6 00 00 andeq      lr, r0, r4, ror #12
00000E7C: 0c 66 01 00 andeq      r6, r1, ip, lsl #12
00000E80: 14 2b 01 00 andeq      r2, r1, r4, lsl fp
00000E84: e4 2a 01 00 andeq      r2, r1, r4, ror #21
00000E88: b4 2a 01 00 strheq     r2, [r1], -r4
00000E8C: 84 2a 01 00 andeq      r2, r1, r4, lsl #21
00000E90: ec 2b 01 00 andeq      r2, r1, ip, ror #23
00000E94: c0 2b 01 00 andeq      r2, r1, r0, asr #23
00000E98: 94 2b 01 00 muleq      r1, r4, fp
00000E9C: 68 2b 01 00 andeq      r2, r1, r8, ror #22
00000EA0: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00000EA4: 1c b0 8d e2 add        fp, sp, #0x1c
00000EA8: 1c d0 4d e2 sub        sp, sp, #0x1c
00000EAC: 00 60 a0 e1 mov        r6, r0
00000EB0: 08 01 9f e5 ldr        r0, [pc, #0x108] ; [0x00000FC0]=0x000163D8
00000EB4: 03 70 a0 e1 mov        r7, r3
00000EB8: 02 40 a0 e1 mov        r4, r2
00000EBC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0001729C; BSS+0x0000729C
00000EC0: 01 50 a0 e1 mov        r5, r1
00000EC4: 30 00 90 e5 ldr        r0, [r0, #0x30]
00000EC8: 18 00 8d e5 str        r0, [sp, #0x18]
00000ECC: f7 19 00 eb bl         #0x76b0 ; forge_hook_getContext@plt
00000ED0: 14 c0 9b e5 ldr        ip, [fp, #0x14]
00000ED4: 07 30 a0 e1 mov        r3, r7
00000ED8: 10 e0 9b e5 ldr        lr, [fp, #0x10]
00000EDC: 00 00 a0 e3 mov        r0, #0
00000EE0: 0c 90 9b e5 ldr        sb, [fp, #0xc]
00000EE4: 01 08 57 e3 cmp        r7, #0x10000
00000EE8: 08 a0 9b e5 ldr        sl, [fp, #8]
00000EEC: 06 00 00 3a blo        #0xf0c
00000EF0: 03 10 13 e2 ands       r1, r3, #3
00000EF4: 00 20 a0 e3 mov        r2, #0
00000EF8: 00 10 a0 e3 mov        r1, #0
00000EFC: 00 10 93 05 ldreq      r1, [r3]
00000F00: 04 00 93 05 ldreq      r0, [r3, #4]
00000F04: 08 20 93 05 ldreq      r2, [r3, #8]
00000F08: 01 00 00 ea b          #0xf14
00000F0C: 00 10 a0 e3 mov        r1, #0
00000F10: 00 20 a0 e3 mov        r2, #0
00000F14: a8 80 9f e5 ldr        r8, [pc, #0xa8] ; [0x00000FC4]=0x00012AB8
00000F18: 08 80 8f e0 add        r8, pc, r8 ; plugin+0x000139D8; BSS+0x000039D8
00000F1C: c0 70 98 e5 ldr        r7, [r8, #0xc0]
00000F20: 07 00 57 e3 cmp        r7, #7
00000F24: 0a 00 00 9a bls        #0xf54
00000F28: 14 c0 8b e5 str        ip, [fp, #0x14]
00000F2C: 06 00 a0 e1 mov        r0, r6
00000F30: 10 e0 8b e5 str        lr, [fp, #0x10]
00000F34: 05 10 a0 e1 mov        r1, r5
00000F38: 0c 90 8b e5 str        sb, [fp, #0xc]
00000F3C: 04 20 a0 e1 mov        r2, r4
00000F40: 08 a0 8b e5 str        sl, [fp, #8]
00000F44: 18 c0 9d e5 ldr        ip, [sp, #0x18]
00000F48: 1c d0 4b e2 sub        sp, fp, #0x1c
00000F4C: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00000F50: 1c ff 2f e1 bx         ip
00000F54: 87 70 87 e0 add        r7, r7, r7, lsl #1
00000F58: 14 60 8d e5 str        r6, [sp, #0x14]
00000F5C: 08 60 a0 e1 mov        r6, r8
00000F60: 87 51 a6 e7 str        r5, [r6, r7, lsl #3]!
00000F64: c0 70 98 e5 ldr        r7, [r8, #0xc0]
00000F68: 0c 00 86 e5 str        r0, [r6, #0xc]
00000F6C: 00 00 a0 e3 mov        r0, #0
00000F70: 08 10 86 e5 str        r1, [r6, #8]
00000F74: 05 10 a0 e1 mov        r1, r5
00000F78: 10 20 86 e5 str        r2, [r6, #0x10]
00000F7C: 04 20 a0 e1 mov        r2, r4
00000F80: 14 00 86 e5 str        r0, [r6, #0x14]
00000F84: 01 00 87 e2 add        r0, r7, #1
00000F88: 04 40 86 e5 str        r4, [r6, #4]
00000F8C: c0 00 88 e5 str        r0, [r8, #0xc0]
00000F90: 00 a0 8d e5 str        sl, [sp]
00000F94: 00 42 8d e9 stmib      sp, {sb, lr}
00000F98: 0c c0 8d e5 str        ip, [sp, #0xc]
00000F9C: 14 00 9d e5 ldr        r0, [sp, #0x14]
00000FA0: 18 70 9d e5 ldr        r7, [sp, #0x18]
00000FA4: 37 ff 2f e1 blx        r7
00000FA8: c0 10 98 e5 ldr        r1, [r8, #0xc0]
00000FAC: 00 00 51 e3 cmp        r1, #0
00000FB0: 01 10 41 12 subne      r1, r1, #1
00000FB4: c0 10 88 15 strne      r1, [r8, #0xc0]
00000FB8: 1c d0 4b e2 sub        sp, fp, #0x1c
00000FBC: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00000FC0: d8 63 01 00 ldrdeq     r6, r7, [r1], -r8
00000FC4: b8 2a 01 00 strheq     r2, [r1], -r8
00000FC8: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00000FCC: 1c b0 8d e2 add        fp, sp, #0x1c
00000FD0: 04 d0 4d e2 sub        sp, sp, #4
00000FD4: 10 8b 2d ed vpush      {d8, d9, d10, d11, d12, d13, d14, d15}
00000FD8: 48 d0 4d e2 sub        sp, sp, #0x48
00000FDC: 00 80 a0 e1 mov        r8, r0
00000FE0: d4 00 92 e5 ldr        r0, [r2, #0xd4]
00000FE4: 41 8a b0 ee vmov.f32   s16, s2
00000FE8: 02 1a 9b ed vldr       s2, [fp, #8]
00000FEC: 00 00 43 e0 sub        r0, r3, r0
00000FF0: 00 aa b7 ee vmov.f32   s20, #1.000000e+00
00000FF4: 41 1a b8 ee vcvt.f32.u32 s2, s2
00000FF8: 02 50 a0 e1 mov        r5, r2
00000FFC: 10 0a 02 ee vmov       s4, r0
00001000: dd 00 d2 e5 ldrb       r0, [r2, #0xdd]
00001004: 60 9a b0 ee vmov.f32   s18, s1
00001008: 18 10 8d e5 str        r1, [sp, #0x18]
0000100C: 42 2a b8 ee vcvt.f32.u32 s4, s4
00001010: 4a 4a b0 ee vmov.f32   s8, s20
00001014: 01 ca 82 ee vdiv.f32   s24, s4, s2
00001018: f9 1a 9f ed vldr       s2, [pc, #0x3e4] ; [0x00001404]=0.07999999821186066
0000101C: 00 2a b1 ee vmov.f32   s4, #4.000000e+00
00001020: 4c 3a 31 ee vsub.f32   s6, s2, s24
00001024: 41 ca b4 ee vcmp.f32   s24, s2
00001028: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
0000102C: 02 4a 03 ee vmla.f32   s8, s6, s4
00001030: 04 1a 20 ee vmul.f32   s2, s0, s8
00001034: 41 0a b0 4e vmovmi.f32 s0, s2
00001038: f2 1a 9f ed vldr       s2, [pc, #0x3c8] ; [0x00001408]=0.800000011920929
0000103C: 00 00 50 e3 cmp        r0, #0
00001040: 54 00 d2 e5 ldrb       r0, [r2, #0x54]
00001044: 1c 00 8d e5 str        r0, [sp, #0x1c]
00001048: 01 ba 20 ee vmul.f32   s22, s0, s2
0000104C: 40 ba b0 1e vmovne.f32 s22, s0
00001050: ed 0a 9f ed vldr       s0, [pc, #0x3b4] ; [0x0000140C]=1.149999976158142
00001054: 02 00 50 e3 cmp        r0, #2
00001058: 00 ea 2b ee vmul.f32   s28, s22, s0
0000105C: eb 0a 9f ed vldr       s0, [pc, #0x3ac] ; [0x00001410]=0.699999988079071
00001060: 40 ca b4 ee vcmp.f32   s24, s0
00001064: 4e ba b0 0e vmoveq.f32 s22, s28
00001068: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
0000106C: 05 00 00 4a bmi        #0x1088
00001070: e7 0a 9f ed vldr       s0, [pc, #0x39c] ; [0x00001414]=-0.699999988079071
00001074: e7 1a 9f ed vldr       s2, [pc, #0x39c] ; [0x00001418]=-0.30000001192092896
00001078: 00 0a 3c ee vadd.f32   s0, s24, s0
0000107C: 01 0a 80 ee vdiv.f32   s0, s0, s2
00001080: 00 1a b7 ee vmov.f32   s2, #1.000000e+00
00001084: 01 aa 30 ee vadd.f32   s20, s0, s2
00001088: 0c 06 9f e5 ldr        r0, [pc, #0x60c] ; [0x0000169C]=0x0000E250
0000108C: 67 c6 06 e3 movw       ip, #0x6667
00001090: c4 10 95 e5 ldr        r1, [r5, #0xc4]
00001094: 66 c6 46 e3 movt       ip, #0x6666 ; constant=0x66666667
00001098: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000F2F0
0000109C: 50 00 c0 f2 vmov.i32   q8, #0
000010A0: 00 00 51 e3 cmp        r1, #0
000010A4: 00 20 a0 e3 mov        r2, #0
000010A8: 01 30 a0 e1 mov        r3, r1
000010AC: 04 fa 90 ed vldr       s30, [r0, #0x10]
000010B0: 00 30 63 42 rsbmi      r3, r3, #0
000010B4: 20 00 8d e2 add        r0, sp, #0x20
000010B8: 35 20 8d e5 str        r2, [sp, #0x35]
000010BC: 0a 00 53 e3 cmp        r3, #0xa
000010C0: 13 fc 57 e7 smmul      r7, r3, ip
000010C4: cf 0a 40 f4 vst1.64    {d16, d17}, [r0]
000010C8: 31 20 8d e5 str        r2, [sp, #0x31]
000010CC: 38 20 8d e5 str        r2, [sp, #0x38]
000010D0: 47 41 a0 e1 asr        r4, r7, #2
000010D4: a7 4f 84 e0 add        r4, r4, r7, lsr #31
000010D8: 04 71 84 e0 add        r7, r4, r4, lsl #2
000010DC: 87 70 43 e0 sub        r7, r3, r7, lsl #1
000010E0: 30 70 87 e2 add        r7, r7, #0x30
000010E4: 30 70 cd e5 strb       r7, [sp, #0x30]
000010E8: 01 70 a0 e3 mov        r7, #1
000010EC: 86 00 00 3a blo        #0x130c
000010F0: 14 fc 57 e7 smmul      r7, r4, ip
000010F4: 27 61 a0 e1 lsr        r6, r7, #2
000010F8: a7 7f 86 e0 add        r7, r6, r7, lsr #31
000010FC: 09 60 84 e2 add        r6, r4, #9
00001100: 07 71 87 e0 add        r7, r7, r7, lsl #2
00001104: 13 00 56 e3 cmp        r6, #0x13
00001108: 87 70 44 e0 sub        r7, r4, r7, lsl #1
0000110C: 30 70 87 e2 add        r7, r7, #0x30
00001110: 31 70 cd e5 strb       r7, [sp, #0x31]
00001114: 02 70 a0 e3 mov        r7, #2
00001118: 7b 00 00 3a blo        #0x130c
0000111C: 1f 75 08 e3 movw       r7, #0x851f
00001120: eb 71 45 e3 movt       r7, #0x51eb ; constant=0x51EB851F
00001124: 13 f7 57 e7 smmul      r7, r3, r7
00001128: c7 62 a0 e1 asr        r6, r7, #5
0000112C: a7 7f 86 e0 add        r7, r6, r7, lsr #31
00001130: 17 fc 56 e7 smmul      r6, r7, ip
00001134: 26 41 a0 e1 lsr        r4, r6, #2
00001138: a6 6f 84 e0 add        r6, r4, r6, lsr #31
0000113C: 06 61 86 e0 add        r6, r6, r6, lsl #2
00001140: 86 60 47 e0 sub        r6, r7, r6, lsl #1
00001144: 30 60 86 e2 add        r6, r6, #0x30
00001148: 32 60 cd e5 strb       r6, [sp, #0x32]
0000114C: 09 60 87 e2 add        r6, r7, #9
00001150: 03 70 a0 e3 mov        r7, #3
00001154: 13 00 56 e3 cmp        r6, #0x13
00001158: 6b 00 00 3a blo        #0x130c
0000115C: d3 7d 04 e3 movw       r7, #0x4dd3
00001160: 62 70 41 e3 movt       r7, #0x1062 ; constant=0x10624DD3
00001164: 13 f7 57 e7 smmul      r7, r3, r7
00001168: 47 63 a0 e1 asr        r6, r7, #6
0000116C: a7 7f 86 e0 add        r7, r6, r7, lsr #31
00001170: 17 fc 56 e7 smmul      r6, r7, ip
00001174: 26 41 a0 e1 lsr        r4, r6, #2
00001178: a6 6f 84 e0 add        r6, r4, r6, lsr #31
0000117C: 06 61 86 e0 add        r6, r6, r6, lsl #2
00001180: 86 60 47 e0 sub        r6, r7, r6, lsl #1
00001184: 30 60 86 e2 add        r6, r6, #0x30
00001188: 33 60 cd e5 strb       r6, [sp, #0x33]
0000118C: 09 60 87 e2 add        r6, r7, #9
00001190: 04 70 a0 e3 mov        r7, #4
00001194: 13 00 56 e3 cmp        r6, #0x13
00001198: 5b 00 00 3a blo        #0x130c
0000119C: ad 7b 08 e3 movw       r7, #0x8bad
000011A0: db 78 46 e3 movt       r7, #0x68db ; constant=0x68DB8BAD
000011A4: 13 f7 57 e7 smmul      r7, r3, r7
000011A8: 47 66 a0 e1 asr        r6, r7, #0xc
000011AC: a7 7f 86 e0 add        r7, r6, r7, lsr #31
000011B0: 17 fc 56 e7 smmul      r6, r7, ip
000011B4: 26 41 a0 e1 lsr        r4, r6, #2
000011B8: a6 6f 84 e0 add        r6, r4, r6, lsr #31
000011BC: 06 61 86 e0 add        r6, r6, r6, lsl #2
000011C0: 86 60 47 e0 sub        r6, r7, r6, lsl #1
000011C4: 30 60 86 e2 add        r6, r6, #0x30
000011C8: 34 60 cd e5 strb       r6, [sp, #0x34]
000011CC: 09 60 87 e2 add        r6, r7, #9
000011D0: 05 70 a0 e3 mov        r7, #5
000011D4: 13 00 56 e3 cmp        r6, #0x13
000011D8: 4b 00 00 3a blo        #0x130c
000011DC: 89 75 0b e3 movw       r7, #0xb589
000011E0: 67 c6 06 e3 movw       ip, #0x6667
000011E4: f8 74 41 e3 movt       r7, #0x14f8 ; constant=0x14F8B589
000011E8: 13 f7 57 e7 smmul      r7, r3, r7
000011EC: c7 66 a0 e1 asr        r6, r7, #0xd
000011F0: a7 7f 86 e0 add        r7, r6, r7, lsr #31
000011F4: 97 0c 04 e0 mul        r4, r7, ip
000011F8: 24 69 a0 e1 lsr        r6, r4, #0x12
000011FC: a4 6f 86 e0 add        r6, r6, r4, lsr #31
00001200: 06 61 86 e0 add        r6, r6, r6, lsl #2
00001204: 86 60 47 e0 sub        r6, r7, r6, lsl #1
00001208: 30 60 86 e2 add        r6, r6, #0x30
0000120C: 35 60 cd e5 strb       r6, [sp, #0x35]
00001210: 09 60 87 e2 add        r6, r7, #9
00001214: 06 70 a0 e3 mov        r7, #6
00001218: 13 00 56 e3 cmp        r6, #0x13
0000121C: 3a 00 00 3a blo        #0x130c
00001220: 83 7e 0d e3 movw       r7, #0xde83
00001224: 1b 73 44 e3 movt       r7, #0x431b ; constant=0x431BDE83; f32=155.8691864013672
00001228: 13 f7 57 e7 smmul      r7, r3, r7
0000122C: 47 69 a0 e1 asr        r6, r7, #0x12
00001230: a7 7f 86 e0 add        r7, r6, r7, lsr #31
00001234: 87 0c 66 e1 smulbb     r6, r7, ip
00001238: 26 49 a0 e1 lsr        r4, r6, #0x12
0000123C: a6 6f 84 e0 add        r6, r4, r6, lsr #31
00001240: 06 61 86 e0 add        r6, r6, r6, lsl #2
00001244: 86 60 47 e0 sub        r6, r7, r6, lsl #1
00001248: 30 60 86 e2 add        r6, r6, #0x30
0000124C: 36 60 cd e5 strb       r6, [sp, #0x36]
00001250: 09 60 87 e2 add        r6, r7, #9
00001254: 07 70 a0 e3 mov        r7, #7
00001258: 13 00 56 e3 cmp        r6, #0x13
0000125C: 2a 00 00 3a blo        #0x130c
00001260: 6b 7a 0c e3 movw       r7, #0xca6b
00001264: 5f 7b 46 e3 movt       r7, #0x6b5f ; constant=0x6B5FCA6B
00001268: 13 f7 57 e7 smmul      r7, r3, r7
0000126C: 47 6b a0 e1 asr        r6, r7, #0x16
00001270: a7 7f 86 e0 add        r7, r6, r7, lsr #31
00001274: 67 66 06 e3 movw       r6, #0x6667
00001278: 87 06 66 e1 smulbb     r6, r7, r6
0000127C: 26 49 a0 e1 lsr        r4, r6, #0x12
00001280: a6 6f 84 e0 add        r6, r4, r6, lsr #31
00001284: 06 61 86 e0 add        r6, r6, r6, lsl #2
00001288: 86 60 47 e0 sub        r6, r7, r6, lsl #1
0000128C: 30 60 86 e2 add        r6, r6, #0x30
00001290: 37 60 cd e5 strb       r6, [sp, #0x37]
00001294: 09 60 87 e2 add        r6, r7, #9
00001298: 08 70 a0 e3 mov        r7, #8
0000129C: 13 00 56 e3 cmp        r6, #0x13
000012A0: 19 00 00 3a blo        #0x130c
000012A4: 89 7b 03 e3 movw       r7, #0x3b89
000012A8: e6 75 45 e3 movt       r7, #0x55e6 ; constant=0x55E63B89
000012AC: 13 f7 57 e7 smmul      r7, r3, r7
000012B0: c7 6c a0 e1 asr        r6, r7, #0x19
000012B4: a7 7f 86 e0 add        r7, r6, r7, lsr #31
000012B8: 67 60 a0 e3 mov        r6, #0x67
000012BC: 87 06 66 e1 smulbb     r6, r7, r6
000012C0: 46 44 a0 e1 asr        r4, r6, #8
000012C4: 24 41 a0 e1 lsr        r4, r4, #2
000012C8: a6 6f 84 e0 add        r6, r4, r6, lsr #31
000012CC: 06 61 86 e0 add        r6, r6, r6, lsl #2
000012D0: 86 60 47 e0 sub        r6, r7, r6, lsl #1
000012D4: 30 60 86 e2 add        r6, r6, #0x30
000012D8: 38 60 cd e5 strb       r6, [sp, #0x38]
000012DC: 09 60 87 e2 add        r6, r7, #9
000012E0: 09 70 a0 e3 mov        r7, #9
000012E4: 13 00 56 e3 cmp        r6, #0x13
000012E8: 07 00 00 3a blo        #0x130c
000012EC: a1 7f 02 e3 movw       r7, #0x2fa1
000012F0: b8 74 44 e3 movt       r7, #0x44b8 ; constant=0x44B82FA1; f32=1473.4884033203125
000012F4: 13 f7 53 e7 smmul      r3, r3, r7
000012F8: 43 7e a0 e1 asr        r7, r3, #0x1c
000012FC: a3 3f 87 e0 add        r3, r7, r3, lsr #31
00001300: 0a 70 a0 e3 mov        r7, #0xa
00001304: 30 30 83 e2 add        r3, r3, #0x30
00001308: 39 30 cd e5 strb       r3, [sp, #0x39]
0000130C: 01 00 71 e3 cmn        r1, #1
00001310: 0c 60 9b e5 ldr        r6, [fp, #0xc]
00001314: 2d 10 a0 d3 movle      r1, #0x2d
00001318: 01 20 a0 d3 movle      r2, #1
0000131C: 20 10 cd d5 strble     r1, [sp, #0x20]
00001320: 30 10 8d e2 add        r1, sp, #0x30
00001324: 01 10 41 e2 sub        r1, r1, #1
00001328: 07 30 d1 e7 ldrb       r3, [r1, r7]
0000132C: 01 70 57 e2 subs       r7, r7, #1
00001330: 02 30 c0 e7 strb       r3, [r0, r2]
00001334: 01 20 82 e2 add        r2, r2, #1
00001338: fa ff ff 1a bne        #0x1328
0000133C: 3c 00 8d e2 add        r0, sp, #0x3c
00001340: 20 10 8d e2 add        r1, sp, #0x20
00001344: 0d 16 00 eb bl         #0x6b80
00001348: 3c 30 8d e2 add        r3, sp, #0x3c
0000134C: 0b 00 93 e8 ldm        r3, {r0, r1, r3}
00001350: 48 a3 9f e5 ldr        sl, [pc, #0x348] ; [0x000016A0]=0x00007F76
00001354: 00 00 50 e3 cmp        r0, #0
00001358: dc 00 d5 e5 ldrb       r0, [r5, #0xdc]
0000135C: 01 30 00 13 movwne     r3, #1
00001360: 0a a0 8f e0 add        sl, pc, sl ; plugin+0x000092DE
00001364: 01 a0 a0 01 moveq      sl, r1
00001368: 00 00 50 e3 cmp        r0, #0
0000136C: 01 00 00 0a beq        #0x1378
00001370: 00 40 a0 e3 mov        r4, #0
00001374: 18 00 00 ea b          #0x13dc
00001378: 24 03 9f e5 ldr        r0, [pc, #0x324] ; [0x000016A4]=0x00015F14
0000137C: 03 70 a0 e1 mov        r7, r3
00001380: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0001729C; BSS+0x0000729C
00001384: 0c 10 90 e5 ldr        r1, [r0, #0xc]
00001388: 01 00 51 e3 cmp        r1, #1
0000138C: 03 00 00 0a beq        #0x13a0
00001390: 02 00 51 e3 cmp        r1, #2
00001394: 03 00 00 1a bne        #0x13a8
00001398: 01 10 a0 e3 mov        r1, #1
0000139C: 09 00 00 ea b          #0x13c8
000013A0: 00 10 a0 e3 mov        r1, #0
000013A4: 07 00 00 ea b          #0x13c8
000013A8: 08 20 90 e5 ldr        r2, [r0, #8]
000013AC: 01 10 a0 e3 mov        r1, #1
000013B0: 01 00 52 e3 cmp        r2, #1
000013B4: 03 00 00 0a beq        #0x13c8
000013B8: 10 00 90 e5 ldr        r0, [r0, #0x10]
000013BC: 01 00 40 e2 sub        r0, r0, #1
000013C0: 10 0f 6f e1 clz        r0, r0
000013C4: a0 12 a0 e1 lsr        r1, r0, #5
000013C8: 05 00 a0 e1 mov        r0, r5
000013CC: 5f fc ff eb bl         #0x550
000013D0: 00 40 a0 e1 mov        r4, r0
000013D4: 01 90 a0 e1 mov        sb, r1
000013D8: 07 30 a0 e1 mov        r3, r7
000013DC: 00 00 56 e3 cmp        r6, #0
000013E0: 1c 00 9d e5 ldr        r0, [sp, #0x1c]
000013E4: 06 40 a0 11 movne      r4, r6
000013E8: 12 90 a0 13 movne      sb, #0x12
000013EC: 02 00 50 e3 cmp        r0, #2
000013F0: 14 80 8d e5 str        r8, [sp, #0x14]
000013F4: 08 00 00 1a bne        #0x141c
000013F8: a8 62 9f e5 ldr        r6, [pc, #0x2a8] ; [0x000016A8]=0x00007FF4
000013FC: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x000093F8
00001400: 14 00 00 ea b          #0x1458
00001404: 0a d7 a3 3d stclo      p7, c13, [r3, #0x28]!
00001408: cd cc 4c 3f svclo      #0x4ccccd
0000140C: 33 33 93 3f svclo      #0x933333
00001410: 33 33 33 3f svclo      #0x333333
00001414: 33 33 33 bf svclt      #0x333333
00001418: 9a 99 99 be mrclt      p9, #4, sb, c9, c10, #4
0000141C: 36 1a 95 ed vldr       s2, [r5, #0xd8]
00001420: 93 0a 9f ed vldr       s0, [pc, #0x24c] ; [0x00001674]=100.0
00001424: 80 02 9f e5 ldr        r0, [pc, #0x280] ; [0x000016AC]=0x00007FB3
00001428: 00 0a 21 ee vmul.f32   s0, s2, s0
0000142C: 91 1a 9f ed vldr       s2, [pc, #0x244] ; [0x00001678]=1000.0
00001430: 78 62 9f e5 ldr        r6, [pc, #0x278] ; [0x000016B0]=0x00006C8E
00001434: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000093EF
00001438: 8f 2a 9f ed vldr       s4, [pc, #0x23c] ; [0x0000167C]=44.5
0000143C: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x000080D2
00001440: 41 0a b4 ee vcmp.f32   s0, s2
00001444: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001448: 42 0a b4 ee vcmp.f32   s0, s4
0000144C: 00 60 a0 51 movpl      r6, r0
00001450: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001454: 00 60 a0 b1 movlt      r6, r0
00001458: 10 2a 1b ee vmov       r2, s22
0000145C: 18 80 9d e5 ldr        r8, [sp, #0x18]
00001460: 03 00 8a e0 add        r0, sl, r3
00001464: 10 30 8d e5 str        r3, [sp, #0x10]
00001468: ff 3f 0f e3 movw       r3, #0xffff
0000146C: 08 00 8d e5 str        r0, [sp, #8]
00001470: 00 70 98 e5 ldr        r7, [r8]
00001474: 3c 00 8d e2 add        r0, sp, #0x3c
00001478: 00 50 a0 e3 mov        r5, #0
0000147C: 7f 3f 47 e3 movt       r3, #0x7f7f ; constant=0x7F7FFFFF
00001480: 20 04 8d e8 stm        sp, {r5, sl}
00001484: 07 10 a0 e1 mov        r1, r7
00001488: 0c 50 8d e5 str        r5, [sp, #0xc]
0000148C: a2 18 00 eb bl         #0x771c ; ImFont_CalcTextSizeA@plt
00001490: 7b 0a 9f ed vldr       s0, [pc, #0x1ec] ; [0x00001684]=0.7200000286102295
00001494: 00 00 54 e3 cmp        r4, #0
00001498: 7a 9a df ed vldr       s19, [pc, #0x1e8] ; [0x00001688]=0.0
0000149C: 00 da 2b ee vmul.f32   s26, s22, s0
000014A0: 76 ba df ed vldr       s23, [pc, #0x1d8] ; [0x00001680]=0.2800000011920929
000014A4: 69 aa f0 ee vmov.f32   s21, s19
000014A8: 0f 8a dd ed vldr       s17, [sp, #0x3c]
000014AC: 0b 00 00 0a beq        #0x14e0
000014B0: 10 2a 1d ee vmov       r2, s26
000014B4: 09 00 84 e0 add        r0, r4, sb
000014B8: 04 10 98 e5 ldr        r1, [r8, #4]
000014BC: ff 3f 0f e3 movw       r3, #0xffff
000014C0: 08 00 8d e5 str        r0, [sp, #8]
000014C4: 3c 00 8d e2 add        r0, sp, #0x3c
000014C8: 7f 3f 47 e3 movt       r3, #0x7f7f ; constant=0x7F7FFFFF
000014CC: 00 50 8d e5 str        r5, [sp]
000014D0: 04 40 8d e5 str        r4, [sp, #4]
000014D4: 0c 50 8d e5 str        r5, [sp, #0xc]
000014D8: 8f 18 00 eb bl         #0x771c ; ImFont_CalcTextSizeA@plt
000014DC: 0f aa dd ed vldr       s21, [sp, #0x3c]
000014E0: 69 0a 9f ed vldr       s0, [pc, #0x1a4] ; [0x0000168C]=1.1200000047683716
000014E4: 4f 8a 0c ee vmls.f32   s16, s24, s30
000014E8: 1c 00 9d e5 ldr        r0, [sp, #0x1c]
000014EC: 2b fa 2b ee vmul.f32   s30, s22, s23
000014F0: 00 ca 2b ee vmul.f32   s24, s22, s0
000014F4: 69 0a b0 ee vmov.f32   s0, s19
000014F8: 02 00 50 e3 cmp        r0, #2
000014FC: 0f 00 00 1a bne        #0x1540
00001500: 10 2a 1c ee vmov       r2, s24
00001504: a8 01 9f e5 ldr        r0, [pc, #0x1a8] ; [0x000016B4]=0x00007FA4
00001508: 00 10 a0 e3 mov        r1, #0
0000150C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000094B8; '![ff14dmg] projection: row-vector[ff14dmg] projection: column-vector'
00001510: 00 10 8d e5 str        r1, [sp]
00001514: 01 30 80 e2 add        r3, r0, #1
00001518: 09 00 8d e9 stmib      sp, {r0, r3}
0000151C: ff 3f 0f e3 movw       r3, #0xffff
00001520: 3c 00 8d e2 add        r0, sp, #0x3c
00001524: 0c 10 8d e5 str        r1, [sp, #0xc]
00001528: 7f 3f 47 e3 movt       r3, #0x7f7f ; constant=0x7F7FFFFF
0000152C: 07 10 a0 e1 mov        r1, r7
00001530: 79 18 00 eb bl         #0x771c ; ImFont_CalcTextSizeA@plt
00001534: 55 1a 9f ed vldr       s2, [pc, #0x154] ; [0x00001690]=0.05999999865889549
00001538: 0f 0a 9d ed vldr       s0, [sp, #0x3c]
0000153C: 01 0a 0e ee vmla.f32   s0, s28, s2
00001540: 2a fa 3f ee vadd.f32   s30, s30, s21
00001544: 00 00 54 e3 cmp        r4, #0
00001548: 00 2a b6 ee vmov.f32   s4, #5.000000e-01
0000154C: 14 80 9d e5 ldr        r8, [sp, #0x14]
00001550: 03 70 86 e2 add        r7, r6, #3
00001554: 4f 1a b0 ee vmov.f32   s2, s30
00001558: 69 1a b0 0e vmoveq.f32 s2, s19
0000155C: 42 8a 0b ee vmls.f32   s16, s22, s4
00001560: 81 1a 38 ee vadd.f32   s2, s17, s2
00001564: 00 0a 31 ee vadd.f32   s0, s2, s0
00001568: 42 9a 00 ee vmls.f32   s18, s0, s4
0000156C: 15 00 00 0a beq        #0x15c8
00001570: 4d 0a 3b ee vsub.f32   s0, s22, s26
00001574: 46 2a 9f ed vldr       s4, [pc, #0x118] ; [0x00001694]=0.7799999713897705
00001578: 48 1a b0 ee vmov.f32   s2, s16
0000157C: 05 00 d7 e5 ldrb       r0, [r7, #5]
00001580: 49 0a f0 ee vmov.f32   s1, s18
00001584: 02 20 d6 e5 ldrb       r2, [r6, #2]
00001588: 4a 1a f0 ee vmov.f32   s3, s20
0000158C: b3 10 d7 e1 ldrh       r1, [r7, #3]
00001590: b0 30 d6 e1 ldrh       r3, [r6]
00001594: 18 60 9d e5 ldr        r6, [sp, #0x18]
00001598: 00 58 81 e1 orr        r5, r1, r0, lsl #16
0000159C: 02 08 83 e1 orr        r0, r3, r2, lsl #16
000015A0: 04 20 a0 e1 mov        r2, r4
000015A4: 02 1a 00 ee vmla.f32   s2, s0, s4
000015A8: 04 10 86 e2 add        r1, r6, #4
000015AC: 4d 0a b0 ee vmov.f32   s0, s26
000015B0: 21 00 8d e8 stm        sp, {r0, r5}
000015B4: 08 00 a0 e1 mov        r0, r8
000015B8: 09 30 a0 e1 mov        r3, sb
000015BC: 3e 00 00 eb bl         #0x16bc
000015C0: 09 9a 3f ee vadd.f32   s18, s30, s18
000015C4: 03 00 00 ea b          #0x15d8
000015C8: 05 00 d7 e5 ldrb       r0, [r7, #5]
000015CC: b3 10 d7 e1 ldrh       r1, [r7, #3]
000015D0: 18 60 9d e5 ldr        r6, [sp, #0x18]
000015D4: 00 58 81 e1 orr        r5, r1, r0, lsl #16
000015D8: 4b 0a b0 ee vmov.f32   s0, s22
000015DC: 02 00 d7 e5 ldrb       r0, [r7, #2]
000015E0: 49 0a f0 ee vmov.f32   s1, s18
000015E4: b0 10 d7 e1 ldrh       r1, [r7]
000015E8: 48 1a b0 ee vmov.f32   s2, s16
000015EC: 10 30 9d e5 ldr        r3, [sp, #0x10]
000015F0: 4a 1a f0 ee vmov.f32   s3, s20
000015F4: 00 48 81 e1 orr        r4, r1, r0, lsl #16
000015F8: 08 00 a0 e1 mov        r0, r8
000015FC: 06 10 a0 e1 mov        r1, r6
00001600: 0a 20 a0 e1 mov        r2, sl
00001604: f0 40 cd e1 strd       r4, r5, [sp]
00001608: 2b 00 00 eb bl         #0x16bc
0000160C: 1c 00 9d e5 ldr        r0, [sp, #0x1c]
00001610: 02 00 50 e3 cmp        r0, #2
00001614: 12 00 00 1a bne        #0x1664
00001618: 4e 1a 3c ee vsub.f32   s2, s24, s28
0000161C: 1b 0a 9f ed vldr       s0, [pc, #0x6c] ; [0x00001690]=0.05999999865889549
00001620: 4a 1a f0 ee vmov.f32   s3, s20
00001624: 8c 20 9f e5 ldr        r2, [pc, #0x8c] ; [0x000016B8]=0x00007E7C
00001628: 00 8a 4e ee vmla.f32   s17, s28, s0
0000162C: 19 0a 9f ed vldr       s0, [pc, #0x64] ; [0x00001698]=-0.8999999761581421
00001630: ff 04 05 e3 movw       r0, #0x54ff
00001634: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000094B8; '![ff14dmg] projection: row-vector[ff14dmg] projection: column-vector'
00001638: b0 00 40 e3 movt       r0, #0xb0 ; constant=0x00B054FF
0000163C: 06 10 a0 e1 mov        r1, r6
00001640: 00 00 8d e5 str        r0, [sp]
00001644: 01 30 a0 e3 mov        r3, #1
00001648: 04 00 8d e5 str        r0, [sp, #4]
0000164C: 08 00 a0 e1 mov        r0, r8
00001650: 00 8a 01 ee vmla.f32   s16, s2, s0
00001654: 4c 0a b0 ee vmov.f32   s0, s24
00001658: 89 0a 78 ee vadd.f32   s1, s17, s18
0000165C: 48 1a b0 ee vmov.f32   s2, s16
00001660: 15 00 00 eb bl         #0x16bc
00001664: 60 d0 4b e2 sub        sp, fp, #0x60
00001668: 10 8b bd ec vpop       {d8, d9, d10, d11, d12, d13, d14, d15}
0000166C: 04 d0 8d e2 add        sp, sp, #4
00001670: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00001674: 00 00 c8 42 sbcmi      r0, r8, #0
00001678: 00 00 7a 44 ldrbtmi    r0, [sl], #-0
0000167C: 00 00 32 42 eorsmi     r0, r2, #0
00001680: 29 5c 8f 3e cdplo      p12, #8, c5, c15, c9, #1
00001684: ec 51 38 3f svclo      #0x3851ec
00001688: 00 00 00 00 andeq      r0, r0, r0
0000168C: 29 5c 8f 3f svclo      #0x8f5c29
00001690: 8f c2 75 3d ldcllo     p2, c12, [r5, #-0x23c]!
00001694: 14 ae 47 3f svclo      #0x47ae14
00001698: 66 66 66 bf svclt      #0x666666
0000169C: 50 e2 00 00 andeq      lr, r0, r0, asr r2
000016A0: 76 7f 00 00 andeq      r7, r0, r6, ror pc
000016A4: 14 5f 01 00 andeq      r5, r1, r4, lsl pc
000016A8: f4 7f 00 00 strdeq     r7, r8, [r0], -r4
000016AC: b3 7f 00 00 strheq     r7, [r0], -r3
000016B0: 8e 6c 00 00 andeq      r6, r0, lr, lsl #25
000016B4: a4 7f 00 00 andeq      r7, r0, r4, lsr #31
000016B8: 7c 7e 00 00 andeq      r7, r0, ip, ror lr
000016BC: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
000016C0: 1c b0 8d e2 add        fp, sp, #0x1c
000016C4: 04 d0 4d e2 sub        sp, sp, #4
000016C8: 10 8b 2d ed vpush      {d8, d9, d10, d11, d12, d13, d14, d15}
000016CC: 28 d0 4d e2 sub        sp, sp, #0x28
000016D0: 41 8a b0 ee vmov.f32   s16, s2
000016D4: fb 1a 9f ed vldr       s2, [pc, #0x3ec] ; [0x00001AC8]=0.09000000357627869
000016D8: fb 2a 9f ed vldr       s4, [pc, #0x3ec] ; [0x00001ACC]=0.10000000149011612
000016DC: 00 ea f0 ee vmov.f32   s29, #2.000000e+00
000016E0: 01 1a 20 ee vmul.f32   s2, s0, s2
000016E4: f9 ba 9f ed vldr       s22, [pc, #0x3e4] ; [0x00001AD0]=0.0
000016E8: 82 2a 21 ee vmul.f32   s4, s3, s4
000016EC: f8 da 9f ed vldr       s26, [pc, #0x3e0] ; [0x00001AD4]=255.0
000016F0: 00 ca b7 ee vmov.f32   s24, #1.000000e+00
000016F4: 03 60 a0 e1 mov        r6, r3
000016F8: 10 4a 10 ee vmov       r4, s0
000016FC: 0c 30 8d e5 str        r3, [sp, #0xc]
00001700: 60 9a b0 ee vmov.f32   s18, s1
00001704: 00 90 a0 e1 mov        sb, r0
00001708: 0c 00 9b e5 ldr        r0, [fp, #0xc]
0000170C: 01 80 a0 e1 mov        r8, r1
00001710: 02 70 a0 e1 mov        r7, r2
00001714: 08 20 8d e5 str        r2, [sp, #8]
00001718: 41 1a b4 ee vcmp.f32   s2, s2
0000171C: ff 04 c0 e3 bic        r0, r0, #0xff000000
00001720: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001724: 40 2a b5 ee vcmp.f32   s4, #0
00001728: 24 00 8d e5 str        r0, [sp, #0x24]
0000172C: 61 aa b0 ee vmov.f32   s20, s3
00001730: 04 20 a0 e1 mov        r2, r4
00001734: 6e 1a b0 6e vmovvs.f32 s2, s29
00001738: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
0000173C: 6e 1a b4 ee vcmp.f32   s2, s29
00001740: 4b 2a b0 4e vmovmi.f32 s4, s22
00001744: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001748: 4c 2a b4 ee vcmp.f32   s4, s24
0000174C: 41 ea f0 ce vmovgt.f32 s29, s2
00001750: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001754: ae 1a 30 ee vadd.f32   s2, s1, s29
00001758: 8b aa 6e ee vmul.f32   s21, s29, s22
0000175C: 10 3a 11 ee vmov       r3, s2
00001760: 2a fa 78 ee vadd.f32   s31, s16, s21
00001764: 4c 2a b0 ce vmovgt.f32 s4, s24
00001768: 00 fa cd ed vstr       s31, [sp]
0000176C: 0d 2a 22 ee vmul.f32   s4, s4, s26
00001770: 0b 0f 42 f2 vmax.f32   d16, d2, d11
00001774: 42 2a b4 ee vcmp.f32   s4, s4
00001778: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
0000177C: 8d 0f 20 f2 vmin.f32   d0, d16, d13
00001780: c0 0a bc ee vcvt.u32.f32 s0, s0
00001784: 10 1a 10 ee vmov       r1, s0
00001788: 00 10 00 63 movwvs     r1, #0
0000178C: 01 5c 80 e1 orr        r5, r0, r1, lsl #24
00001790: 09 00 a0 e1 mov        r0, sb
00001794: 08 10 a0 e1 mov        r1, r8
00001798: 04 50 8d e5 str        r5, [sp, #4]
0000179C: af 0d 00 eb bl         #0x4e60
000017A0: cc 1a 9f ed vldr       s2, [pc, #0x330] ; [0x00001AD8]=0.8659999966621399
000017A4: 00 0a b6 ee vmov.f32   s0, #5.000000e-01
000017A8: 09 00 a0 e1 mov        r0, sb
000017AC: 08 10 a0 e1 mov        r1, r8
000017B0: 81 ca 6e ee vmul.f32   s25, s29, s2
000017B4: 04 20 a0 e1 mov        r2, r4
000017B8: a0 00 8d e9 stmib      sp, {r5, r7}
000017BC: 0c 60 8d e5 str        r6, [sp, #0xc]
000017C0: 80 ea 2e ee vmul.f32   s28, s29, s0
000017C4: 2c 0a 39 ee vadd.f32   s0, s18, s25
000017C8: 0e fa 38 ee vadd.f32   s30, s16, s28
000017CC: 10 3a 10 ee vmov       r3, s0
000017D0: 00 fa 8d ed vstr       s30, [sp]
000017D4: 1c 30 8d e5 str        r3, [sp, #0x1c]
000017D8: a0 0d 00 eb bl         #0x4e60
000017DC: 0e 0a 39 ee vadd.f32   s0, s18, s28
000017E0: 09 00 a0 e1 mov        r0, sb
000017E4: 2c ca 78 ee vadd.f32   s25, s16, s25
000017E8: 08 10 a0 e1 mov        r1, r8
000017EC: 04 20 a0 e1 mov        r2, r4
000017F0: a0 00 8d e9 stmib      sp, {r5, r7}
000017F4: 0c 60 8d e5 str        r6, [sp, #0xc]
000017F8: 10 3a 10 ee vmov       r3, s0
000017FC: 00 ca cd ed vstr       s25, [sp]
00001800: 20 30 8d e5 str        r3, [sp, #0x20]
00001804: 95 0d 00 eb bl         #0x4e60
00001808: 2e 0a 38 ee vadd.f32   s0, s16, s29
0000180C: 09 00 a0 e1 mov        r0, sb
00001810: 08 10 a0 e1 mov        r1, r8
00001814: 04 20 a0 e1 mov        r2, r4
00001818: a0 00 8d e9 stmib      sp, {r5, r7}
0000181C: 0c 60 8d e5 str        r6, [sp, #0xc]
00001820: 00 0a 8d ed vstr       s0, [sp]
00001824: 2a 0a 39 ee vadd.f32   s0, s18, s21
00001828: 10 3a 10 ee vmov       r3, s0
0000182C: 18 30 8d e5 str        r3, [sp, #0x18]
00001830: 8a 0d 00 eb bl         #0x4e60
00001834: 00 0a be ee vmov.f32   s0, #-5.000000e-01
00001838: 09 00 a0 e1 mov        r0, sb
0000183C: 08 10 a0 e1 mov        r1, r8
00001840: 04 20 a0 e1 mov        r2, r4
00001844: a0 00 8d e9 stmib      sp, {r5, r7}
00001848: 0c 60 8d e5 str        r6, [sp, #0xc]
0000184C: 00 ca cd ed vstr       s25, [sp]
00001850: 80 8a 6e ee vmul.f32   s17, s29, s0
00001854: 28 0a 39 ee vadd.f32   s0, s18, s17
00001858: 10 3a 10 ee vmov       r3, s0
0000185C: 14 30 8d e5 str        r3, [sp, #0x14]
00001860: 7e 0d 00 eb bl         #0x4e60
00001864: 9c ca df ed vldr       s25, [pc, #0x270] ; [0x00001ADC]=-0.8659999966621399
00001868: 09 00 a0 e1 mov        r0, sb
0000186C: 08 10 a0 e1 mov        r1, r8
00001870: 04 20 a0 e1 mov        r2, r4
00001874: ac 9a 6e ee vmul.f32   s19, s29, s25
00001878: a0 00 8d e9 stmib      sp, {r5, r7}
0000187C: 0c 60 8d e5 str        r6, [sp, #0xc]
00001880: 00 fa 8d ed vstr       s30, [sp]
00001884: 29 0a 39 ee vadd.f32   s0, s18, s19
00001888: 10 aa 10 ee vmov       sl, s0
0000188C: 0a 30 a0 e1 mov        r3, sl
00001890: 72 0d 00 eb bl         #0x4e60
00001894: 6e 0a 39 ee vsub.f32   s0, s18, s29
00001898: 09 00 a0 e1 mov        r0, sb
0000189C: 08 10 a0 e1 mov        r1, r8
000018A0: 04 20 a0 e1 mov        r2, r4
000018A4: a0 00 8d e9 stmib      sp, {r5, r7}
000018A8: 0c 60 8d e5 str        r6, [sp, #0xc]
000018AC: 00 fa cd ed vstr       s31, [sp]
000018B0: 10 3a 10 ee vmov       r3, s0
000018B4: 69 0d 00 eb bl         #0x4e60
000018B8: 28 8a 78 ee vadd.f32   s17, s16, s17
000018BC: 09 00 a0 e1 mov        r0, sb
000018C0: 08 10 a0 e1 mov        r1, r8
000018C4: 04 20 a0 e1 mov        r2, r4
000018C8: 0a 30 a0 e1 mov        r3, sl
000018CC: a0 00 8d e9 stmib      sp, {r5, r7}
000018D0: 0c 60 8d e5 str        r6, [sp, #0xc]
000018D4: 00 8a cd ed vstr       s17, [sp]
000018D8: 60 0d 00 eb bl         #0x4e60
000018DC: 29 9a 78 ee vadd.f32   s19, s16, s19
000018E0: 14 30 9d e5 ldr        r3, [sp, #0x14]
000018E4: 09 00 a0 e1 mov        r0, sb
000018E8: 08 10 a0 e1 mov        r1, r8
000018EC: 04 20 a0 e1 mov        r2, r4
000018F0: a0 00 8d e9 stmib      sp, {r5, r7}
000018F4: 0c 60 8d e5 str        r6, [sp, #0xc]
000018F8: 00 9a cd ed vstr       s19, [sp]
000018FC: 57 0d 00 eb bl         #0x4e60
00001900: 6e 0a 38 ee vsub.f32   s0, s16, s29
00001904: 18 30 9d e5 ldr        r3, [sp, #0x18]
00001908: 09 00 a0 e1 mov        r0, sb
0000190C: 08 10 a0 e1 mov        r1, r8
00001910: 04 20 a0 e1 mov        r2, r4
00001914: a0 00 8d e9 stmib      sp, {r5, r7}
00001918: 0c 60 8d e5 str        r6, [sp, #0xc]
0000191C: 00 0a 8d ed vstr       s0, [sp]
00001920: 4e 0d 00 eb bl         #0x4e60
00001924: 20 30 9d e5 ldr        r3, [sp, #0x20]
00001928: 09 00 a0 e1 mov        r0, sb
0000192C: 08 10 a0 e1 mov        r1, r8
00001930: 04 20 a0 e1 mov        r2, r4
00001934: a0 00 8d e9 stmib      sp, {r5, r7}
00001938: 0c 60 8d e5 str        r6, [sp, #0xc]
0000193C: 00 9a cd ed vstr       s19, [sp]
00001940: 46 0d 00 eb bl         #0x4e60
00001944: 1c 30 9d e5 ldr        r3, [sp, #0x1c]
00001948: 09 00 a0 e1 mov        r0, sb
0000194C: 08 10 a0 e1 mov        r1, r8
00001950: 04 20 a0 e1 mov        r2, r4
00001954: a0 00 8d e9 stmib      sp, {r5, r7}
00001958: 04 50 a0 e1 mov        r5, r4
0000195C: 0c 60 8d e5 str        r6, [sp, #0xc]
00001960: 00 8a cd ed vstr       s17, [sp]
00001964: 3d 0d 00 eb bl         #0x4e60
00001968: f9 0a 9f ed vldr       s0, [pc, #0x3e4] ; [0x00001D54]=0.1599999964237213
0000196C: 0b 8a 6e ee vmul.f32   s17, s28, s22
00001970: 24 10 9d e5 ldr        r1, [sp, #0x24]
00001974: 04 20 a0 e1 mov        r2, r4
00001978: 00 0a 2a ee vmul.f32   s0, s20, s0
0000197C: 20 30 9d e5 ldr        r3, [sp, #0x20]
00001980: 08 70 8d e5 str        r7, [sp, #8]
00001984: 0c 60 8d e5 str        r6, [sp, #0xc]
00001988: 28 ea 78 ee vadd.f32   s29, s16, s17
0000198C: 40 0a b5 ee vcmp.f32   s0, #0
00001990: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001994: 00 ea cd ed vstr       s29, [sp]
00001998: 4b 0a b0 4e vmovmi.f32 s0, s22
0000199C: 4c 0a b4 ee vcmp.f32   s0, s24
000019A0: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
000019A4: 4c 0a b0 ce vmovgt.f32 s0, s24
000019A8: 0d 0a 20 ee vmul.f32   s0, s0, s26
000019AC: 0b 0f 40 f2 vmax.f32   d16, d0, d11
000019B0: 40 0a b4 ee vcmp.f32   s0, s0
000019B4: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
000019B8: 8d 1f 20 f2 vmin.f32   d1, d16, d13
000019BC: c1 1a bc ee vcvt.u32.f32 s2, s2
000019C0: 10 0a 11 ee vmov       r0, s2
000019C4: 00 00 00 63 movwvs     r0, #0
000019C8: 00 ac 81 e1 orr        sl, r1, r0, lsl #24
000019CC: 09 00 a0 e1 mov        r0, sb
000019D0: 08 10 a0 e1 mov        r1, r8
000019D4: 04 a0 8d e5 str        sl, [sp, #4]
000019D8: 20 0d 00 eb bl         #0x4e60
000019DC: 00 0a b6 ee vmov.f32   s0, #5.000000e-01
000019E0: 09 00 a0 e1 mov        r0, sb
000019E4: 08 10 a0 e1 mov        r1, r8
000019E8: 04 20 a0 e1 mov        r2, r4
000019EC: 04 a0 8d e5 str        sl, [sp, #4]
000019F0: 08 70 8d e5 str        r7, [sp, #8]
000019F4: 0c 60 8d e5 str        r6, [sp, #0xc]
000019F8: 00 9a 6e ee vmul.f32   s19, s28, s0
000019FC: d3 0a 9f ed vldr       s0, [pc, #0x34c] ; [0x00001D50]=0.8659999966621399
00001A00: 00 fa 6e ee vmul.f32   s31, s28, s0
00001A04: 29 aa 78 ee vadd.f32   s21, s16, s19
00001A08: 2f 0a 39 ee vadd.f32   s0, s18, s31
00001A0C: 00 aa cd ed vstr       s21, [sp]
00001A10: 10 3a 10 ee vmov       r3, s0
00001A14: 20 30 8d e5 str        r3, [sp, #0x20]
00001A18: 10 0d 00 eb bl         #0x4e60
00001A1C: 29 0a 39 ee vadd.f32   s0, s18, s19
00001A20: 09 00 a0 e1 mov        r0, sb
00001A24: 2f fa 78 ee vadd.f32   s31, s16, s31
00001A28: 08 10 a0 e1 mov        r1, r8
00001A2C: 04 20 a0 e1 mov        r2, r4
00001A30: 04 a0 8d e5 str        sl, [sp, #4]
00001A34: 08 70 8d e5 str        r7, [sp, #8]
00001A38: 0c 60 8d e5 str        r6, [sp, #0xc]
00001A3C: 10 3a 10 ee vmov       r3, s0
00001A40: 00 fa cd ed vstr       s31, [sp]
00001A44: 1c 30 8d e5 str        r3, [sp, #0x1c]
00001A48: 04 0d 00 eb bl         #0x4e60
00001A4C: 28 0a 39 ee vadd.f32   s0, s18, s17
00001A50: 09 00 a0 e1 mov        r0, sb
00001A54: 08 10 a0 e1 mov        r1, r8
00001A58: 04 20 a0 e1 mov        r2, r4
00001A5C: 04 a0 8d e5 str        sl, [sp, #4]
00001A60: 08 70 8d e5 str        r7, [sp, #8]
00001A64: 0c 60 8d e5 str        r6, [sp, #0xc]
00001A68: 00 fa 8d ed vstr       s30, [sp]
00001A6C: 10 3a 10 ee vmov       r3, s0
00001A70: 18 30 8d e5 str        r3, [sp, #0x18]
00001A74: f9 0c 00 eb bl         #0x4e60
00001A78: 00 0a be ee vmov.f32   s0, #-5.000000e-01
00001A7C: 09 00 a0 e1 mov        r0, sb
00001A80: 08 10 a0 e1 mov        r1, r8
00001A84: 04 20 a0 e1 mov        r2, r4
00001A88: 04 a0 8d e5 str        sl, [sp, #4]
00001A8C: 08 70 8d e5 str        r7, [sp, #8]
00001A90: 0c 60 8d e5 str        r6, [sp, #0xc]
00001A94: 00 fa cd ed vstr       s31, [sp]
00001A98: 00 fa 2e ee vmul.f32   s30, s28, s0
00001A9C: 0f 0a 39 ee vadd.f32   s0, s18, s30
00001AA0: 10 3a 10 ee vmov       r3, s0
00001AA4: 14 30 8d e5 str        r3, [sp, #0x14]
00001AA8: ec 0c 00 eb bl         #0x4e60
00001AAC: 2c 8a 6e ee vmul.f32   s17, s28, s25
00001AB0: 09 00 a0 e1 mov        r0, sb
00001AB4: 08 10 a0 e1 mov        r1, r8
00001AB8: 05 20 a0 e1 mov        r2, r5
00001ABC: 04 a0 8d e5 str        sl, [sp, #4]
00001AC0: 08 70 8d e5 str        r7, [sp, #8]
00001AC4: 05 00 00 ea b          #0x1ae0
00001AC8: ec 51 b8 3d ldclo      p1, c5, [r8, #0x3b0]!
00001ACC: cd cc cc 3d stcllo     p12, c12, [ip, #0x334]
00001AD0: 00 00 00 00 andeq      r0, r0, r0
00001AD4: 00 00 7f 43 cmnmi      pc, #0
00001AD8: 2d b2 5d 3f svclo      #0x5db22d
00001ADC: 2d b2 5d bf svclt      #0x5db22d
00001AE0: 0c 60 8d e5 str        r6, [sp, #0xc]
00001AE4: 00 aa cd ed vstr       s21, [sp]
00001AE8: 28 0a 39 ee vadd.f32   s0, s18, s17
00001AEC: 10 4a 10 ee vmov       r4, s0
00001AF0: 04 30 a0 e1 mov        r3, r4
00001AF4: d9 0c 00 eb bl         #0x4e60
00001AF8: 4e 0a 39 ee vsub.f32   s0, s18, s28
00001AFC: 09 00 a0 e1 mov        r0, sb
00001B00: 08 10 a0 e1 mov        r1, r8
00001B04: 05 20 a0 e1 mov        r2, r5
00001B08: 04 a0 8d e5 str        sl, [sp, #4]
00001B0C: 08 70 8d e5 str        r7, [sp, #8]
00001B10: 0c 60 8d e5 str        r6, [sp, #0xc]
00001B14: 00 ea cd ed vstr       s29, [sp]
00001B18: 10 3a 10 ee vmov       r3, s0
00001B1C: cf 0c 00 eb bl         #0x4e60
00001B20: 0f fa 38 ee vadd.f32   s30, s16, s30
00001B24: 09 00 a0 e1 mov        r0, sb
00001B28: 08 10 a0 e1 mov        r1, r8
00001B2C: 05 20 a0 e1 mov        r2, r5
00001B30: 04 30 a0 e1 mov        r3, r4
00001B34: 04 a0 8d e5 str        sl, [sp, #4]
00001B38: 08 70 8d e5 str        r7, [sp, #8]
00001B3C: 0c 60 8d e5 str        r6, [sp, #0xc]
00001B40: 00 fa 8d ed vstr       s30, [sp]
00001B44: c5 0c 00 eb bl         #0x4e60
00001B48: 28 8a 78 ee vadd.f32   s17, s16, s17
00001B4C: 14 30 9d e5 ldr        r3, [sp, #0x14]
00001B50: 09 00 a0 e1 mov        r0, sb
00001B54: 08 10 a0 e1 mov        r1, r8
00001B58: 05 20 a0 e1 mov        r2, r5
00001B5C: 04 a0 8d e5 str        sl, [sp, #4]
00001B60: 08 70 8d e5 str        r7, [sp, #8]
00001B64: 0c 60 8d e5 str        r6, [sp, #0xc]
00001B68: 00 8a cd ed vstr       s17, [sp]
00001B6C: bb 0c 00 eb bl         #0x4e60
00001B70: 4e 0a 38 ee vsub.f32   s0, s16, s28
00001B74: 18 30 9d e5 ldr        r3, [sp, #0x18]
00001B78: 09 00 a0 e1 mov        r0, sb
00001B7C: 08 10 a0 e1 mov        r1, r8
00001B80: 05 20 a0 e1 mov        r2, r5
00001B84: 04 a0 8d e5 str        sl, [sp, #4]
00001B88: 08 70 8d e5 str        r7, [sp, #8]
00001B8C: 0c 60 8d e5 str        r6, [sp, #0xc]
00001B90: 00 0a 8d ed vstr       s0, [sp]
00001B94: b1 0c 00 eb bl         #0x4e60
00001B98: 1c 30 9d e5 ldr        r3, [sp, #0x1c]
00001B9C: 09 00 a0 e1 mov        r0, sb
00001BA0: 08 10 a0 e1 mov        r1, r8
00001BA4: 05 20 a0 e1 mov        r2, r5
00001BA8: 04 a0 8d e5 str        sl, [sp, #4]
00001BAC: 08 70 8d e5 str        r7, [sp, #8]
00001BB0: 0c 60 8d e5 str        r6, [sp, #0xc]
00001BB4: 00 8a cd ed vstr       s17, [sp]
00001BB8: a8 0c 00 eb bl         #0x4e60
00001BBC: 20 30 9d e5 ldr        r3, [sp, #0x20]
00001BC0: 09 00 a0 e1 mov        r0, sb
00001BC4: 08 10 a0 e1 mov        r1, r8
00001BC8: 05 20 a0 e1 mov        r2, r5
00001BCC: 04 a0 8d e5 str        sl, [sp, #4]
00001BD0: 07 40 a0 e1 mov        r4, r7
00001BD4: 08 70 8d e5 str        r7, [sp, #8]
00001BD8: 06 70 a0 e1 mov        r7, r6
00001BDC: 0c 60 8d e5 str        r6, [sp, #0xc]
00001BE0: 00 fa 8d ed vstr       s30, [sp]
00001BE4: 9d 0c 00 eb bl         #0x4e60
00001BE8: 5a 0a 9f ed vldr       s0, [pc, #0x168] ; [0x00001D58]=0.550000011920929
00001BEC: 00 ea bf ee vmov.f32   s28, #-1.000000e+00
00001BF0: 0b fa 38 ee vadd.f32   s30, s16, s22
00001BF4: 24 10 9d e5 ldr        r1, [sp, #0x24]
00001BF8: 00 0a 2a ee vmul.f32   s0, s20, s0
00001BFC: 05 20 a0 e1 mov        r2, r5
00001C00: 08 40 8d e5 str        r4, [sp, #8]
00001C04: 0c 70 8d e5 str        r7, [sp, #0xc]
00001C08: 0e 2a 39 ee vadd.f32   s4, s18, s28
00001C0C: 00 fa 8d ed vstr       s30, [sp]
00001C10: 40 0a b5 ee vcmp.f32   s0, #0
00001C14: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001C18: 10 3a 12 ee vmov       r3, s4
00001C1C: 4b 0a b0 4e vmovmi.f32 s0, s22
00001C20: 4c 0a b4 ee vcmp.f32   s0, s24
00001C24: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001C28: 4c 0a b0 ce vmovgt.f32 s0, s24
00001C2C: 0d 0a 20 ee vmul.f32   s0, s0, s26
00001C30: 0b 0f 40 f2 vmax.f32   d16, d0, d11
00001C34: 40 0a b4 ee vcmp.f32   s0, s0
00001C38: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001C3C: 8d 1f 20 f2 vmin.f32   d1, d16, d13
00001C40: c1 1a bc ee vcvt.u32.f32 s2, s2
00001C44: 10 0a 11 ee vmov       r0, s2
00001C48: 00 00 00 63 movwvs     r0, #0
00001C4C: 00 6c 81 e1 orr        r6, r1, r0, lsl #24
00001C50: 09 00 a0 e1 mov        r0, sb
00001C54: 08 10 a0 e1 mov        r1, r8
00001C58: 04 60 8d e5 str        r6, [sp, #4]
00001C5C: 7f 0c 00 eb bl         #0x4e60
00001C60: 0c 0a 39 ee vadd.f32   s0, s18, s24
00001C64: 09 00 a0 e1 mov        r0, sb
00001C68: 08 10 a0 e1 mov        r1, r8
00001C6C: 05 20 a0 e1 mov        r2, r5
00001C70: 04 60 8d e5 str        r6, [sp, #4]
00001C74: 08 40 8d e5 str        r4, [sp, #8]
00001C78: 0c 70 8d e5 str        r7, [sp, #0xc]
00001C7C: 00 fa 8d ed vstr       s30, [sp]
00001C80: 10 3a 10 ee vmov       r3, s0
00001C84: 75 0c 00 eb bl         #0x4e60
00001C88: 0b 0a 39 ee vadd.f32   s0, s18, s22
00001C8C: 09 00 a0 e1 mov        r0, sb
00001C90: 08 10 a0 e1 mov        r1, r8
00001C94: 05 20 a0 e1 mov        r2, r5
00001C98: 04 60 8d e5 str        r6, [sp, #4]
00001C9C: 08 40 8d e5 str        r4, [sp, #8]
00001CA0: 0c 70 8d e5 str        r7, [sp, #0xc]
00001CA4: 10 aa 10 ee vmov       sl, s0
00001CA8: 0e 0a 38 ee vadd.f32   s0, s16, s28
00001CAC: 00 0a 8d ed vstr       s0, [sp]
00001CB0: 0a 30 a0 e1 mov        r3, sl
00001CB4: 69 0c 00 eb bl         #0x4e60
00001CB8: 0c 0a 38 ee vadd.f32   s0, s16, s24
00001CBC: 09 00 a0 e1 mov        r0, sb
00001CC0: 08 10 a0 e1 mov        r1, r8
00001CC4: 05 20 a0 e1 mov        r2, r5
00001CC8: 0a 30 a0 e1 mov        r3, sl
00001CCC: 04 60 8d e5 str        r6, [sp, #4]
00001CD0: 08 40 8d e5 str        r4, [sp, #8]
00001CD4: 0c 70 8d e5 str        r7, [sp, #0xc]
00001CD8: 00 0a 8d ed vstr       s0, [sp]
00001CDC: 5f 0c 00 eb bl         #0x4e60
00001CE0: 40 aa b5 ee vcmp.f32   s20, #0
00001CE4: 08 00 9b e5 ldr        r0, [fp, #8]
00001CE8: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001CEC: 10 3a 19 ee vmov       r3, s18
00001CF0: ff 04 c0 e3 bic        r0, r0, #0xff000000
00001CF4: 05 20 a0 e1 mov        r2, r5
00001CF8: 00 8a 8d ed vstr       s16, [sp]
00001CFC: 4b aa b0 4e vmovmi.f32 s20, s22
00001D00: 4c aa b4 ee vcmp.f32   s20, s24
00001D04: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001D08: 4c aa b0 ce vmovgt.f32 s20, s24
00001D0C: 0d 0a 2a ee vmul.f32   s0, s20, s26
00001D10: 0b 0f 40 f2 vmax.f32   d16, d0, d11
00001D14: 40 0a b4 ee vcmp.f32   s0, s0
00001D18: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00001D1C: 8d 1f 20 f2 vmin.f32   d1, d16, d13
00001D20: c1 1a bc ee vcvt.u32.f32 s2, s2
00001D24: 10 1a 11 ee vmov       r1, s2
00001D28: 00 10 00 63 movwvs     r1, #0
00001D2C: 01 0c 80 e1 orr        r0, r0, r1, lsl #24
00001D30: 08 10 a0 e1 mov        r1, r8
00001D34: 91 00 8d e9 stmib      sp, {r0, r4, r7}
00001D38: 09 00 a0 e1 mov        r0, sb
00001D3C: 47 0c 00 eb bl         #0x4e60
00001D40: 60 d0 4b e2 sub        sp, fp, #0x60
00001D44: 10 8b bd ec vpop       {d8, d9, d10, d11, d12, d13, d14, d15}
00001D48: 04 d0 8d e2 add        sp, sp, #4
00001D4C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00001D50: 2d b2 5d 3f svclo      #0x5db22d
00001D54: 0a d7 23 3e cdplo      p7, #2, c13, c3, c10, #0
00001D58: cd cc 0c 3f svclo      #0xccccd
00001D5C: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00001D60: 1c b0 8d e2 add        fp, sp, #0x1c
00001D64: 04 d0 4d e2 sub        sp, sp, #4
00001D68: 4c 40 9f e5 ldr        r4, [pc, #0x4c] ; [0x00001DBC]=0x0001551C
00001D6C: 03 80 a0 e1 mov        r8, r3
00001D70: 02 90 a0 e1 mov        sb, r2
00001D74: 01 60 a0 e1 mov        r6, r1
00001D78: 04 40 8f e0 add        r4, pc, r4 ; plugin+0x0001729C; BSS+0x0000729C
00001D7C: 00 70 a0 e1 mov        r7, r0
00001D80: 48 a0 94 e5 ldr        sl, [r4, #0x48]
00001D84: 49 16 00 eb bl         #0x76b0 ; forge_hook_getContext@plt
00001D88: 20 00 84 e2 add        r0, r4, #0x20
00001D8C: 9f 5f 90 e1 ldrex      r5, [r0]
00001D90: 97 1f 80 e1 strex      r1, r7, [r0]
00001D94: 00 00 51 e3 cmp        r1, #0
00001D98: fa ff ff 1a bne        #0x1d88
00001D9C: 07 00 a0 e1 mov        r0, r7
00001DA0: 06 10 a0 e1 mov        r1, r6
00001DA4: 09 20 a0 e1 mov        r2, sb
00001DA8: 08 30 a0 e1 mov        r3, r8
00001DAC: 3a ff 2f e1 blx        sl
00001DB0: 20 50 84 e5 str        r5, [r4, #0x20]
00001DB4: 1c d0 4b e2 sub        sp, fp, #0x1c
00001DB8: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00001DBC: 1c 55 01 00 andeq      r5, r1, ip, lsl r5
00001DC0: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00001DC4: 1c b0 8d e2 add        fp, sp, #0x1c
00001DC8: 04 d0 4d e2 sub        sp, sp, #4
00001DCC: 8c 42 9f e5 ldr        r4, [pc, #0x28c] ; [0x00002060]=0x000154B8
00001DD0: 03 80 a0 e1 mov        r8, r3
00001DD4: 02 a0 a0 e1 mov        sl, r2
00001DD8: 01 60 a0 e1 mov        r6, r1
00001DDC: 04 40 8f e0 add        r4, pc, r4 ; plugin+0x0001729C; BSS+0x0000729C
00001DE0: 00 70 a0 e1 mov        r7, r0
00001DE4: 4c 50 94 e5 ldr        r5, [r4, #0x4c]
00001DE8: 30 16 00 eb bl         #0x76b0 ; forge_hook_getContext@plt
00001DEC: 07 00 a0 e1 mov        r0, r7
00001DF0: 06 10 a0 e1 mov        r1, r6
00001DF4: 0a 20 a0 e1 mov        r2, sl
00001DF8: 08 30 a0 e1 mov        r3, r8
00001DFC: 35 ff 2f e1 blx        r5
00001E00: 20 10 94 e5 ldr        r1, [r4, #0x20]
00001E04: 28 20 84 e2 add        r2, r4, #0x28
00001E08: 9f 3f 92 e1 ldrex      r3, [r2]
00001E0C: 01 30 83 e2 add        r3, r3, #1
00001E10: 93 7f 82 e1 strex      r7, r3, [r2]
00001E14: 00 00 57 e3 cmp        r7, #0
00001E18: f9 ff ff 1a bne        #0x1e04
00001E1C: 01 08 51 e3 cmp        r1, #0x10000
00001E20: 8c 00 00 3a blo        #0x2058
00001E24: 03 20 11 e2 ands       r2, r1, #3
00001E28: 8a 00 00 1a bne        #0x2058
00001E2C: 01 08 56 e3 cmp        r6, #0x10000
00001E30: 88 00 00 3a blo        #0x2058
00001E34: 03 20 16 e2 ands       r2, r6, #3
00001E38: 86 00 00 1a bne        #0x2058
00001E3C: 01 08 5a e3 cmp        sl, #0x10000
00001E40: 84 00 00 3a blo        #0x2058
00001E44: 03 20 1a e2 ands       r2, sl, #3
00001E48: 82 00 00 1a bne        #0x2058
00001E4C: 01 08 58 e3 cmp        r8, #0x10000
00001E50: 80 00 00 3a blo        #0x2058
00001E54: 03 20 18 e2 ands       r2, r8, #3
00001E58: 7e 00 00 1a bne        #0x2058
00001E5C: 24 10 91 e5 ldr        r1, [r1, #0x24]
00001E60: 00 70 a0 e3 mov        r7, #0
00001E64: 00 90 a0 e1 mov        sb, r0
00001E68: 01 08 51 e3 cmp        r1, #0x10000
00001E6C: 01 00 00 3a blo        #0x1e78
00001E70: 03 00 11 e2 ands       r0, r1, #3
00001E74: 00 70 91 05 ldreq      r7, [r1]
00001E78: b3 0a 00 eb bl         #0x494c
00001E7C: 0c 1d 00 e3 movw       r1, #0xd0c
00001E80: 73 11 40 e3 movt       r1, #0x173 ; constant=0x01730D0C
00001E84: 01 10 80 e0 add        r1, r0, r1
00001E88: 01 00 57 e1 cmp        r7, r1
00001E8C: 02 00 00 1a bne        #0x1e9c
00001E90: 00 70 a0 e3 mov        r7, #0
00001E94: 09 00 a0 e1 mov        r0, sb
00001E98: 13 00 00 ea b          #0x1eec
00001E9C: 00 50 98 e5 ldr        r5, [r8]
00001EA0: 00 00 47 e0 sub        r0, r7, r0
00001EA4: 04 30 98 e5 ldr        r3, [r8, #4]
00001EA8: 08 20 98 e5 ldr        r2, [r8, #8]
00001EAC: 00 00 55 e3 cmp        r5, #0
00001EB0: 0c 10 98 e5 ldr        r1, [r8, #0xc]
00001EB4: 00 00 53 03 cmpeq      r3, #0
00001EB8: 18 00 84 e5 str        r0, [r4, #0x18]
00001EBC: 12 08 81 e6 pkhbt      r0, r1, r2, lsl #0x10
00001EC0: 1c 00 84 e5 str        r0, [r4, #0x1c]
00001EC4: 09 00 a0 e1 mov        r0, sb
00001EC8: 62 00 00 1a bne        #0x2058
00001ECC: 0a 2d 42 e2 sub        r2, r2, #0x280
00001ED0: 36 0d 52 e3 cmp        r2, #0xd80
00001ED4: 5f 00 00 8a bhi        #0x2058
00001ED8: 5a 1f 41 e2 sub        r1, r1, #0x168
00001EDC: 01 70 a0 e3 mov        r7, #1
00001EE0: 99 2e 00 e3 movw       r2, #0xe99
00001EE4: 02 00 51 e1 cmp        r1, r2
00001EE8: 5a 00 00 2a bhs        #0x2058
00001EEC: 07 11 84 e0 add        r1, r4, r7, lsl #2
00001EF0: 54 20 81 e2 add        r2, r1, #0x54
00001EF4: 9f 3e 92 e1 ldaex      r3, [r2]
00001EF8: 01 30 83 e2 add        r3, r3, #1
00001EFC: 93 5f 82 e1 strex      r5, r3, [r2]
00001F00: 00 00 55 e3 cmp        r5, #0
00001F04: fa ff ff 1a bne        #0x1ef4
00001F08: 54 31 9f e5 ldr        r3, [pc, #0x154] ; [0x00002064]=0x0001199C
00001F0C: 87 71 87 e0 add        r7, r7, r7, lsl #3
00001F10: 00 50 96 e5 ldr        r5, [r6]
00001F14: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x000138B8; BSS+0x000038B8
00001F18: 07 52 a3 e7 str        r5, [r3, r7, lsl #4]!
00001F1C: 00 70 9a e5 ldr        r7, [sl]
00001F20: 40 70 83 e5 str        r7, [r3, #0x40]
00001F24: 04 70 96 e5 ldr        r7, [r6, #4]
00001F28: 04 70 83 e5 str        r7, [r3, #4]
00001F2C: 04 70 9a e5 ldr        r7, [sl, #4]
00001F30: 44 70 83 e5 str        r7, [r3, #0x44]
00001F34: 08 70 96 e5 ldr        r7, [r6, #8]
00001F38: 08 70 83 e5 str        r7, [r3, #8]
00001F3C: 08 70 9a e5 ldr        r7, [sl, #8]
00001F40: 48 70 83 e5 str        r7, [r3, #0x48]
00001F44: 0c 70 96 e5 ldr        r7, [r6, #0xc]
00001F48: 0c 70 83 e5 str        r7, [r3, #0xc]
00001F4C: 0c 70 9a e5 ldr        r7, [sl, #0xc]
00001F50: 4c 70 83 e5 str        r7, [r3, #0x4c]
00001F54: 10 70 96 e5 ldr        r7, [r6, #0x10]
00001F58: 10 70 83 e5 str        r7, [r3, #0x10]
00001F5C: 10 70 9a e5 ldr        r7, [sl, #0x10]
00001F60: 50 70 83 e5 str        r7, [r3, #0x50]
00001F64: 14 70 96 e5 ldr        r7, [r6, #0x14]
00001F68: 14 70 83 e5 str        r7, [r3, #0x14]
00001F6C: 14 70 9a e5 ldr        r7, [sl, #0x14]
00001F70: 54 70 83 e5 str        r7, [r3, #0x54]
00001F74: 18 70 96 e5 ldr        r7, [r6, #0x18]
00001F78: 18 70 83 e5 str        r7, [r3, #0x18]
00001F7C: 18 70 9a e5 ldr        r7, [sl, #0x18]
00001F80: 58 70 83 e5 str        r7, [r3, #0x58]
00001F84: 1c 70 96 e5 ldr        r7, [r6, #0x1c]
00001F88: 1c 70 83 e5 str        r7, [r3, #0x1c]
00001F8C: 1c 70 9a e5 ldr        r7, [sl, #0x1c]
00001F90: 5c 70 83 e5 str        r7, [r3, #0x5c]
00001F94: 20 70 96 e5 ldr        r7, [r6, #0x20]
00001F98: 20 70 83 e5 str        r7, [r3, #0x20]
00001F9C: 20 70 9a e5 ldr        r7, [sl, #0x20]
00001FA0: 60 70 83 e5 str        r7, [r3, #0x60]
00001FA4: 24 70 96 e5 ldr        r7, [r6, #0x24]
00001FA8: 24 70 83 e5 str        r7, [r3, #0x24]
00001FAC: 24 70 9a e5 ldr        r7, [sl, #0x24]
00001FB0: 64 70 83 e5 str        r7, [r3, #0x64]
00001FB4: 28 70 96 e5 ldr        r7, [r6, #0x28]
00001FB8: 28 70 83 e5 str        r7, [r3, #0x28]
00001FBC: 28 70 9a e5 ldr        r7, [sl, #0x28]
00001FC0: 68 70 83 e5 str        r7, [r3, #0x68]
00001FC4: 2c 70 96 e5 ldr        r7, [r6, #0x2c]
00001FC8: 2c 70 83 e5 str        r7, [r3, #0x2c]
00001FCC: 2c 70 9a e5 ldr        r7, [sl, #0x2c]
00001FD0: 6c 70 83 e5 str        r7, [r3, #0x6c]
00001FD4: 30 70 96 e5 ldr        r7, [r6, #0x30]
00001FD8: 30 70 83 e5 str        r7, [r3, #0x30]
00001FDC: 30 70 9a e5 ldr        r7, [sl, #0x30]
00001FE0: 70 70 83 e5 str        r7, [r3, #0x70]
00001FE4: 34 70 96 e5 ldr        r7, [r6, #0x34]
00001FE8: 34 70 83 e5 str        r7, [r3, #0x34]
00001FEC: 34 70 9a e5 ldr        r7, [sl, #0x34]
00001FF0: 74 70 83 e5 str        r7, [r3, #0x74]
00001FF4: 38 70 96 e5 ldr        r7, [r6, #0x38]
00001FF8: 38 70 83 e5 str        r7, [r3, #0x38]
00001FFC: 38 70 9a e5 ldr        r7, [sl, #0x38]
00002000: 78 70 83 e5 str        r7, [r3, #0x78]
00002004: 3c 70 96 e5 ldr        r7, [r6, #0x3c]
00002008: 3c 70 83 e5 str        r7, [r3, #0x3c]
0000200C: 3c 70 9a e5 ldr        r7, [sl, #0x3c]
00002010: 7c 70 83 e5 str        r7, [r3, #0x7c]
00002014: 00 70 98 e5 ldr        r7, [r8]
00002018: 80 70 83 e5 str        r7, [r3, #0x80]
0000201C: 04 70 98 e5 ldr        r7, [r8, #4]
00002020: 84 70 83 e5 str        r7, [r3, #0x84]
00002024: 08 70 98 e5 ldr        r7, [r8, #8]
00002028: 88 70 83 e5 str        r7, [r3, #0x88]
0000202C: 0c 70 98 e5 ldr        r7, [r8, #0xc]
00002030: 8c 70 83 e5 str        r7, [r3, #0x8c]
00002034: 9f 3f 92 e1 ldrex      r3, [r2]
00002038: 01 30 83 e2 add        r3, r3, #1
0000203C: 93 7e 82 e1 stlex      r7, r3, [r2]
00002040: 00 00 57 e3 cmp        r7, #0
00002044: fa ff ff 1a bne        #0x2034
00002048: 18 20 9f e5 ldr        r2, [pc, #0x18] ; [0x00002068]=0x0000D29C
0000204C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000F2F0
00002050: 04 20 92 e5 ldr        r2, [r2, #4]
00002054: 5c 20 81 e5 str        r2, [r1, #0x5c]
00002058: 1c d0 4b e2 sub        sp, fp, #0x1c
0000205C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00002060: b8 54 01 00 strheq     r5, [r1], -r8
00002064: 9c 19 01 00 muleq      r1, ip, sb
00002068: 9c d2 00 00 muleq      r0, ip, r2
0000206C: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00002070: 1c b0 8d e2 add        fp, sp, #0x1c
00002074: 04 d0 4d e2 sub        sp, sp, #4
00002078: 04 8b 2d ed vpush      {d8, d9}
0000207C: 0a dd 4d e2 sub        sp, sp, #0x280
00002080: 00 70 a0 e1 mov        r7, r0
00002084: b4 0e 9f e5 ldr        r0, [pc, #0xeb4] ; [0x00002F40]=0x00015204
00002088: 03 60 a0 e1 mov        r6, r3
0000208C: 02 50 a0 e1 mov        r5, r2
00002090: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0001729C; BSS+0x0000729C
00002094: 01 90 a0 e1 mov        sb, r1
00002098: 50 40 90 e5 ldr        r4, [r0, #0x50]
0000209C: 83 15 00 eb bl         #0x76b0 ; forge_hook_getContext@plt
000020A0: 07 00 a0 e1 mov        r0, r7
000020A4: 09 10 a0 e1 mov        r1, sb
000020A8: 05 20 a0 e1 mov        r2, r5
000020AC: 06 30 a0 e1 mov        r3, r6
000020B0: 34 ff 2f e1 blx        r4
000020B4: 70 10 bf e6 sxth       r1, r0
000020B8: 00 00 51 e3 cmp        r1, #0
000020BC: 82 03 00 da ble        #0x2ecc
000020C0: 7c 2e 9f e5 ldr        r2, [pc, #0xe7c] ; [0x00002F44]=0x0001190C
000020C4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000139D8; BSS+0x000039D8
000020C8: c0 30 92 e5 ldr        r3, [r2, #0xc0]
000020CC: 00 00 53 e3 cmp        r3, #0
000020D0: 7d 03 00 0a beq        #0x2ecc
000020D4: 01 10 43 e2 sub        r1, r3, #1
000020D8: 08 00 53 e3 cmp        r3, #8
000020DC: 7e 03 00 8a bhi        #0x2edc
000020E0: 81 10 81 e0 add        r1, r1, r1, lsl #1
000020E4: 81 41 b2 e7 ldr        r4, [r2, r1, lsl #3]!
000020E8: 14 80 92 e5 ldr        r8, [r2, #0x14]
000020EC: 04 10 92 e5 ldr        r1, [r2, #4]
000020F0: 02 0b d2 ed vldr       d16, [r2, #8]
000020F4: 10 20 92 e5 ldr        r2, [r2, #0x10]
000020F8: 07 00 51 e1 cmp        r1, r7
000020FC: b8 20 8d e5 str        r2, [sp, #0xb8]
00002100: 2c 0b cd ed vstr       d16, [sp, #0xb0]
00002104: 70 03 00 1a bne        #0x2ecc
00002108: 01 08 54 e3 cmp        r4, #0x10000
0000210C: 6e 03 00 3a blo        #0x2ecc
00002110: 03 10 14 e2 ands       r1, r4, #3
00002114: 6c 03 00 1a bne        #0x2ecc
00002118: 10 70 d4 e5 ldrb       r7, [r4, #0x10]
0000211C: 0c 10 a0 e3 mov        r1, #0xc
00002120: ac 00 8d e5 str        r0, [sp, #0xac]
00002124: 00 00 57 e3 cmp        r7, #0
00002128: 03 00 57 13 cmpne      r7, #3
0000212C: 70 10 a0 13 movne      r1, #0x70
00002130: 6e 70 d4 15 ldrbne     r7, [r4, #0x6e]
00002134: 04 00 91 e7 ldr        r0, [r1, r4]
00002138: a8 80 8d e5 str        r8, [sp, #0xa8]
0000213C: 04 00 8d e5 str        r0, [sp, #4]
00002140: 00 00 50 e3 cmp        r0, #0
00002144: a4 70 8d e5 str        r7, [sp, #0xa4]
00002148: 1a 00 00 0a beq        #0x21b8
0000214C: fe 09 00 eb bl         #0x494c
00002150: 48 1a 0c e3 movw       r1, #0xca48
00002154: 58 2b 05 e3 movw       r2, #0x5b58
00002158: 88 11 40 e3 movt       r1, #0x188 ; constant=0x0188CA48
0000215C: 88 21 40 e3 movt       r2, #0x188 ; constant=0x01885B58
00002160: 01 10 90 e7 ldr        r1, [r0, r1]
00002164: 00 c0 a0 e3 mov        ip, #0
00002168: 02 00 90 e7 ldr        r0, [r0, r2]
0000216C: 01 08 51 e3 cmp        r1, #0x10000
00002170: 0e 00 00 3a blo        #0x21b0
00002174: 03 20 11 e2 ands       r2, r1, #3
00002178: 0c 00 00 1a bne        #0x21b0
0000217C: 01 08 50 e3 cmp        r0, #0x10000
00002180: 0a 00 00 3a blo        #0x21b0
00002184: 03 20 10 e2 ands       r2, r0, #3
00002188: 08 00 00 1a bne        #0x21b0
0000218C: 30 10 91 e5 ldr        r1, [r1, #0x30]
00002190: 03 00 51 e3 cmp        r1, #3
00002194: 05 00 00 8a bhi        #0x21b0
00002198: 01 01 80 e0 add        r0, r0, r1, lsl #2
0000219C: 1c 00 90 e5 ldr        r0, [r0, #0x1c]
000021A0: 04 10 9d e5 ldr        r1, [sp, #4]
000021A4: 00 00 41 e0 sub        r0, r1, r0
000021A8: 10 0f 6f e1 clz        r0, r0
000021AC: a0 c2 a0 e1 lsr        ip, r0, #5
000021B0: 0c 70 a0 e1 mov        r7, ip
000021B4: 00 00 00 ea b          #0x21bc
000021B8: 00 70 a0 e3 mov        r7, #0
000021BC: 00 00 94 e5 ldr        r0, [r4]
000021C0: a0 00 8d e5 str        r0, [sp, #0xa0]
000021C4: 04 00 94 e5 ldr        r0, [r4, #4]
000021C8: 9c 00 8d e5 str        r0, [sp, #0x9c]
000021CC: 08 00 94 e5 ldr        r0, [r4, #8]
000021D0: 98 00 8d e5 str        r0, [sp, #0x98]
000021D4: 0c 00 94 e5 ldr        r0, [r4, #0xc]
000021D8: 94 00 8d e5 str        r0, [sp, #0x94]
000021DC: 10 00 94 e5 ldr        r0, [r4, #0x10]
000021E0: 90 00 8d e5 str        r0, [sp, #0x90]
000021E4: 14 00 94 e5 ldr        r0, [r4, #0x14]
000021E8: 8c 00 8d e5 str        r0, [sp, #0x8c]
000021EC: 18 00 94 e5 ldr        r0, [r4, #0x18]
000021F0: 88 00 8d e5 str        r0, [sp, #0x88]
000021F4: 1c 00 94 e5 ldr        r0, [r4, #0x1c]
000021F8: 84 00 8d e5 str        r0, [sp, #0x84]
000021FC: 20 00 94 e5 ldr        r0, [r4, #0x20]
00002200: 80 00 8d e5 str        r0, [sp, #0x80]
00002204: 24 00 94 e5 ldr        r0, [r4, #0x24]
00002208: 7c 00 8d e5 str        r0, [sp, #0x7c]
0000220C: 28 00 94 e5 ldr        r0, [r4, #0x28]
00002210: 78 00 8d e5 str        r0, [sp, #0x78]
00002214: 2c 00 94 e5 ldr        r0, [r4, #0x2c]
00002218: 74 00 8d e5 str        r0, [sp, #0x74]
0000221C: 30 00 94 e5 ldr        r0, [r4, #0x30]
00002220: 70 00 8d e5 str        r0, [sp, #0x70]
00002224: 34 00 94 e5 ldr        r0, [r4, #0x34]
00002228: 6c 00 8d e5 str        r0, [sp, #0x6c]
0000222C: 38 00 94 e5 ldr        r0, [r4, #0x38]
00002230: 68 00 8d e5 str        r0, [sp, #0x68]
00002234: 3c 00 94 e5 ldr        r0, [r4, #0x3c]
00002238: 64 00 8d e5 str        r0, [sp, #0x64]
0000223C: 40 00 94 e5 ldr        r0, [r4, #0x40]
00002240: 60 00 8d e5 str        r0, [sp, #0x60]
00002244: 44 00 94 e5 ldr        r0, [r4, #0x44]
00002248: 5c 00 8d e5 str        r0, [sp, #0x5c]
0000224C: 48 00 94 e5 ldr        r0, [r4, #0x48]
00002250: 58 00 8d e5 str        r0, [sp, #0x58]
00002254: 4c 00 94 e5 ldr        r0, [r4, #0x4c]
00002258: 54 00 8d e5 str        r0, [sp, #0x54]
0000225C: 50 00 94 e5 ldr        r0, [r4, #0x50]
00002260: 50 00 8d e5 str        r0, [sp, #0x50]
00002264: 54 00 94 e5 ldr        r0, [r4, #0x54]
00002268: 4c 00 8d e5 str        r0, [sp, #0x4c]
0000226C: 58 00 94 e5 ldr        r0, [r4, #0x58]
00002270: 48 00 8d e5 str        r0, [sp, #0x48]
00002274: 5c 00 94 e5 ldr        r0, [r4, #0x5c]
00002278: 44 00 8d e5 str        r0, [sp, #0x44]
0000227C: 60 00 94 e5 ldr        r0, [r4, #0x60]
00002280: 40 00 8d e5 str        r0, [sp, #0x40]
00002284: 64 00 94 e5 ldr        r0, [r4, #0x64]
00002288: 3c 00 8d e5 str        r0, [sp, #0x3c]
0000228C: 68 00 94 e5 ldr        r0, [r4, #0x68]
00002290: 38 00 8d e5 str        r0, [sp, #0x38]
00002294: 6c 00 94 e5 ldr        r0, [r4, #0x6c]
00002298: 34 00 8d e5 str        r0, [sp, #0x34]
0000229C: 70 00 94 e5 ldr        r0, [r4, #0x70]
000022A0: 30 00 8d e5 str        r0, [sp, #0x30]
000022A4: 74 00 94 e5 ldr        r0, [r4, #0x74]
000022A8: 2c 00 8d e5 str        r0, [sp, #0x2c]
000022AC: 78 00 94 e5 ldr        r0, [r4, #0x78]
000022B0: 28 00 8d e5 str        r0, [sp, #0x28]
000022B4: 7c 00 94 e5 ldr        r0, [r4, #0x7c]
000022B8: 24 00 8d e5 str        r0, [sp, #0x24]
000022BC: 80 00 94 e5 ldr        r0, [r4, #0x80]
000022C0: 20 00 8d e5 str        r0, [sp, #0x20]
000022C4: 84 00 94 e5 ldr        r0, [r4, #0x84]
000022C8: 1c 00 8d e5 str        r0, [sp, #0x1c]
000022CC: 88 00 94 e5 ldr        r0, [r4, #0x88]
000022D0: 18 00 8d e5 str        r0, [sp, #0x18]
000022D4: 8c 00 94 e5 ldr        r0, [r4, #0x8c]
000022D8: 14 00 8d e5 str        r0, [sp, #0x14]
000022DC: 90 00 94 e5 ldr        r0, [r4, #0x90]
000022E0: 10 00 8d e5 str        r0, [sp, #0x10]
000022E4: 04 00 a0 e1 mov        r0, r4
000022E8: 94 10 94 e5 ldr        r1, [r4, #0x94]
000022EC: 0c 10 8d e5 str        r1, [sp, #0xc]
000022F0: 98 10 94 e5 ldr        r1, [r4, #0x98]
000022F4: 08 10 8d e5 str        r1, [sp, #8]
000022F8: 9c 40 94 e5 ldr        r4, [r4, #0x9c]
000022FC: a0 e0 90 e5 ldr        lr, [r0, #0xa0]
00002300: a4 c0 90 e5 ldr        ip, [r0, #0xa4]
00002304: a8 30 90 e5 ldr        r3, [r0, #0xa8]
00002308: ac 20 90 e5 ldr        r2, [r0, #0xac]
0000230C: b0 10 90 e5 ldr        r1, [r0, #0xb0]
00002310: 00 00 8d e5 str        r0, [sp]
00002314: b4 00 90 e5 ldr        r0, [r0, #0xb4]
00002318: b8 a0 9d e5 ldr        sl, [sp, #0xb8]
0000231C: 80 a1 8d e5 str        sl, [sp, #0x180]
00002320: 20 ac 9f e5 ldr        sl, [pc, #0xc20] ; [0x00002F48]=0x0000CFC0
00002324: 2c 0b dd ed vldr       d16, [sp, #0xb0]
00002328: 0a a0 8f e0 add        sl, pc, sl ; plugin+0x0000F2F0
0000232C: 5e 0b cd ed vstr       d16, [sp, #0x178]
00002330: 04 a0 9a e5 ldr        sl, [sl, #4]
00002334: 74 01 8d e5 str        r0, [sp, #0x174]
00002338: 08 00 9d e5 ldr        r0, [sp, #8]
0000233C: 58 01 8d e5 str        r0, [sp, #0x158]
00002340: 0c 00 9d e5 ldr        r0, [sp, #0xc]
00002344: 54 01 8d e5 str        r0, [sp, #0x154]
00002348: 10 00 9d e5 ldr        r0, [sp, #0x10]
0000234C: 50 01 8d e5 str        r0, [sp, #0x150]
00002350: 14 00 9d e5 ldr        r0, [sp, #0x14]
00002354: 4c 01 8d e5 str        r0, [sp, #0x14c]
00002358: 18 00 9d e5 ldr        r0, [sp, #0x18]
0000235C: 48 01 8d e5 str        r0, [sp, #0x148]
00002360: 1c 00 9d e5 ldr        r0, [sp, #0x1c]
00002364: 44 01 8d e5 str        r0, [sp, #0x144]
00002368: 20 00 9d e5 ldr        r0, [sp, #0x20]
0000236C: 40 01 8d e5 str        r0, [sp, #0x140]
00002370: 24 00 9d e5 ldr        r0, [sp, #0x24]
00002374: 3c 01 8d e5 str        r0, [sp, #0x13c]
00002378: 28 00 9d e5 ldr        r0, [sp, #0x28]
0000237C: 38 01 8d e5 str        r0, [sp, #0x138]
00002380: 2c 00 9d e5 ldr        r0, [sp, #0x2c]
00002384: 34 01 8d e5 str        r0, [sp, #0x134]
00002388: 30 00 9d e5 ldr        r0, [sp, #0x30]
0000238C: 30 01 8d e5 str        r0, [sp, #0x130]
00002390: 34 00 9d e5 ldr        r0, [sp, #0x34]
00002394: 2c 01 8d e5 str        r0, [sp, #0x12c]
00002398: 38 00 9d e5 ldr        r0, [sp, #0x38]
0000239C: 28 01 8d e5 str        r0, [sp, #0x128]
000023A0: 3c 00 9d e5 ldr        r0, [sp, #0x3c]
000023A4: 24 01 8d e5 str        r0, [sp, #0x124]
000023A8: 40 00 9d e5 ldr        r0, [sp, #0x40]
000023AC: 20 01 8d e5 str        r0, [sp, #0x120]
000023B0: 44 00 9d e5 ldr        r0, [sp, #0x44]
000023B4: 1c 01 8d e5 str        r0, [sp, #0x11c]
000023B8: 48 00 9d e5 ldr        r0, [sp, #0x48]
000023BC: 18 01 8d e5 str        r0, [sp, #0x118]
000023C0: 4c 00 9d e5 ldr        r0, [sp, #0x4c]
000023C4: 14 01 8d e5 str        r0, [sp, #0x114]
000023C8: 50 00 9d e5 ldr        r0, [sp, #0x50]
000023CC: 10 01 8d e5 str        r0, [sp, #0x110]
000023D0: 54 00 9d e5 ldr        r0, [sp, #0x54]
000023D4: 0c 01 8d e5 str        r0, [sp, #0x10c]
000023D8: 58 00 9d e5 ldr        r0, [sp, #0x58]
000023DC: 08 01 8d e5 str        r0, [sp, #0x108]
000023E0: 5c 00 9d e5 ldr        r0, [sp, #0x5c]
000023E4: 04 01 8d e5 str        r0, [sp, #0x104]
000023E8: 60 00 9d e5 ldr        r0, [sp, #0x60]
000023EC: 00 01 8d e5 str        r0, [sp, #0x100]
000023F0: 64 00 9d e5 ldr        r0, [sp, #0x64]
000023F4: fc 00 8d e5 str        r0, [sp, #0xfc]
000023F8: 68 00 9d e5 ldr        r0, [sp, #0x68]
000023FC: f8 00 8d e5 str        r0, [sp, #0xf8]
00002400: 6c 00 9d e5 ldr        r0, [sp, #0x6c]
00002404: f4 00 8d e5 str        r0, [sp, #0xf4]
00002408: 70 00 9d e5 ldr        r0, [sp, #0x70]
0000240C: f0 00 8d e5 str        r0, [sp, #0xf0]
00002410: 74 00 9d e5 ldr        r0, [sp, #0x74]
00002414: ec 00 8d e5 str        r0, [sp, #0xec]
00002418: 78 00 9d e5 ldr        r0, [sp, #0x78]
0000241C: e8 00 8d e5 str        r0, [sp, #0xe8]
00002420: 7c 00 9d e5 ldr        r0, [sp, #0x7c]
00002424: e4 00 8d e5 str        r0, [sp, #0xe4]
00002428: 80 00 9d e5 ldr        r0, [sp, #0x80]
0000242C: e0 00 8d e5 str        r0, [sp, #0xe0]
00002430: 84 00 9d e5 ldr        r0, [sp, #0x84]
00002434: dc 00 8d e5 str        r0, [sp, #0xdc]
00002438: 88 00 9d e5 ldr        r0, [sp, #0x88]
0000243C: d8 00 8d e5 str        r0, [sp, #0xd8]
00002440: 8c 00 9d e5 ldr        r0, [sp, #0x8c]
00002444: d4 00 8d e5 str        r0, [sp, #0xd4]
00002448: 90 00 9d e5 ldr        r0, [sp, #0x90]
0000244C: d0 00 8d e5 str        r0, [sp, #0xd0]
00002450: 94 00 9d e5 ldr        r0, [sp, #0x94]
00002454: 70 11 8d e5 str        r1, [sp, #0x170]
00002458: ac 10 9d e5 ldr        r1, [sp, #0xac]
0000245C: cc 00 8d e5 str        r0, [sp, #0xcc]
00002460: 98 00 9d e5 ldr        r0, [sp, #0x98]
00002464: 9d 71 cd e5 strb       r7, [sp, #0x19d]
00002468: 9f 17 df e7 bfc        r1, #0xf, #0x11
0000246C: a4 70 9d e5 ldr        r7, [sp, #0xa4]
00002470: c8 00 8d e5 str        r0, [sp, #0xc8]
00002474: 9c 00 9d e5 ldr        r0, [sp, #0x9c]
00002478: 9c 71 cd e5 strb       r7, [sp, #0x19c]
0000247C: 63 7f 8d e2 add        r7, sp, #0x18c
00002480: a8 80 9d e5 ldr        r8, [sp, #0xa8]
00002484: c4 00 8d e5 str        r0, [sp, #0xc4]
00002488: a0 00 9d e5 ldr        r0, [sp, #0xa0]
0000248C: 98 81 8d e5 str        r8, [sp, #0x198]
00002490: 60 04 87 e8 stm        r7, {r5, r6, sl}
00002494: 88 91 8d e5 str        sb, [sp, #0x188]
00002498: 6c 21 8d e5 str        r2, [sp, #0x16c]
0000249C: 68 31 8d e5 str        r3, [sp, #0x168]
000024A0: 64 c1 8d e5 str        ip, [sp, #0x164]
000024A4: 60 e1 8d e5 str        lr, [sp, #0x160]
000024A8: 5c 41 8d e5 str        r4, [sp, #0x15c]
000024AC: c0 00 8d e5 str        r0, [sp, #0xc0]
000024B0: 84 11 8d e5 str        r1, [sp, #0x184]
000024B4: 90 6a 9f e5 ldr        r6, [pc, #0xa90] ; [0x00002F4C]=0x00014DDC
000024B8: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0001729C; BSS+0x0000729C
000024BC: 9f 0e d6 e1 ldaexb     r0, [r6]
000024C0: a8 10 8d e5 str        r1, [sp, #0xa8]
000024C4: 00 00 50 e3 cmp        r0, #0
000024C8: 88 02 00 1a bne        #0x2ef0
000024CC: 01 00 a0 e3 mov        r0, #1
000024D0: 90 1f c6 e1 strexb     r1, r0, [r6]
000024D4: 00 00 51 e3 cmp        r1, #0
000024D8: 85 02 00 1a bne        #0x2ef4
000024DC: 70 0a 9f e5 ldr        r0, [pc, #0xa70] ; [0x00002F54]=0x0000DBC0
000024E0: 0e 1b a0 e3 mov        r1, #0x3800
000024E4: e0 20 a0 e3 mov        r2, #0xe0
000024E8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000100B0; BSS+0x000000B0
000024EC: 00 40 a0 e1 mov        r4, r0
000024F0: 01 50 b4 e7 ldr        r5, [r4, r1]!
000024F4: 3f 10 05 e2 and        r1, r5, #0x3f
000024F8: 81 11 61 e0 rsb        r1, r1, r1, lsl #3
000024FC: 81 02 80 e0 add        r0, r0, r1, lsl #5
00002500: c0 10 8d e2 add        r1, sp, #0xc0
00002504: db 13 00 eb bl         #0x7478
00002508: 01 00 85 e2 add        r0, r5, #1
0000250C: 00 00 84 e5 str        r0, [r4]
00002510: 00 00 a0 e3 mov        r0, #0
00002514: 90 fc c6 e1 stlb       r0, [r6]
00002518: 38 0a 9f e5 ldr        r0, [pc, #0xa38] ; [0x00002F58]=0x0000CDCC
0000251C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000F2F0
00002520: 00 00 d0 e5 ldrb       r0, [r0]
00002524: 00 00 50 e3 cmp        r0, #0
00002528: 66 02 00 0a beq        #0x2ec8
0000252C: 04 00 9d e5 ldr        r0, [sp, #4]
00002530: a4 00 0b e5 str        r0, [fp, #-0xa4]
00002534: 20 0a 9f e5 ldr        r0, [pc, #0xa20] ; [0x00002F5C]=0x0000CF14
00002538: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
0000253C: 00 00 90 e5 ldr        r0, [r0]
00002540: 03 00 50 e3 cmp        r0, #3
00002544: 42 00 00 3a blo        #0x2654
00002548: c0 00 8d e2 add        r0, sp, #0xc0
0000254C: 0c ca 9f e5 ldr        ip, [pc, #0xa0c] ; [0x00002F60]=0x00006B75
00002550: d8 20 80 e2 add        r2, r0, #0xd8
00002554: d4 30 80 e2 add        r3, r0, #0xd4
00002558: d0 70 80 e2 add        r7, r0, #0xd0
0000255C: cc 60 80 e2 add        r6, r0, #0xcc
00002560: c8 50 80 e2 add        r5, r0, #0xc8
00002564: dc 40 80 e2 add        r4, r0, #0xdc
00002568: c4 10 80 e2 add        r1, r0, #0xc4
0000256C: 9d 01 dd e5 ldrb       r0, [sp, #0x19d]
00002570: 94 00 4b e5 strb       r0, [fp, #-0x94]
00002574: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x000090F1
00002578: e4 09 9f e5 ldr        r0, [pc, #0x9e4] ; [0x00002F64]=0x0000CED4
0000257C: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002580: cc 00 0b e5 str        r0, [fp, #-0xcc]
00002584: d0 20 0b e5 str        r2, [fp, #-0xd0]
00002588: d8 29 9f e5 ldr        r2, [pc, #0x9d8] ; [0x00002F68]=0x0000CEB4
0000258C: 02 20 9f e7 ldr        r2, [pc, r2] ; [0x0000F448]=0x00005934; relocated pointer -> plugin+0x00005934
00002590: f4 00 0b e5 str        r0, [fp, #-0xf4]
00002594: a4 00 4b e2 sub        r0, fp, #0xa4
00002598: d4 20 0b e5 str        r2, [fp, #-0xd4]
0000259C: d8 30 0b e5 str        r3, [fp, #-0xd8]
000025A0: dc 20 0b e5 str        r2, [fp, #-0xdc]
000025A4: e0 70 0b e5 str        r7, [fp, #-0xe0]
000025A8: e4 20 0b e5 str        r2, [fp, #-0xe4]
000025AC: e8 60 0b e5 str        r6, [fp, #-0xe8]
000025B0: ec 20 0b e5 str        r2, [fp, #-0xec]
000025B4: f0 50 0b e5 str        r5, [fp, #-0xf0]
000025B8: f8 00 0b e5 str        r0, [fp, #-0xf8]
000025BC: a8 09 9f e5 ldr        r0, [pc, #0x9a8] ; [0x00002F6C]=0x0000CE94
000025C0: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F45C]=0x00005880; relocated pointer -> plugin+0x00005880
000025C4: fc 00 0b e5 str        r0, [fp, #-0xfc]
000025C8: 04 01 0b e5 str        r0, [fp, #-0x104]
000025CC: 94 00 4b e2 sub        r0, fp, #0x94
000025D0: 00 41 0b e5 str        r4, [fp, #-0x100]
000025D4: 08 01 0b e5 str        r0, [fp, #-0x108]
000025D8: 90 09 9f e5 ldr        r0, [pc, #0x990] ; [0x00002F70]=0x0000CE68
000025DC: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F44C]=0x00005A90; relocated pointer -> plugin+0x00005A90
000025E0: 0c 01 0b e5 str        r0, [fp, #-0x10c]
000025E4: 11 0e 4b e2 sub        r0, fp, #0x110
000025E8: 3c 00 0b e5 str        r0, [fp, #-0x3c]
000025EC: 10 00 a0 e3 mov        r0, #0x10
000025F0: 10 11 0b e5 str        r1, [fp, #-0x110]
000025F4: 03 10 a0 e3 mov        r1, #3
000025F8: 40 c0 0b e5 str        ip, [fp, #-0x40]
000025FC: 44 00 0b e5 str        r0, [fp, #-0x44]
00002600: 6c 29 9f e5 ldr        r2, [pc, #0x96c] ; [0x00002F74]=0x00006A2D
00002604: 4c 10 0b e5 str        r1, [fp, #-0x4c]
00002608: 0a 10 a0 e3 mov        r1, #0xa
0000260C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009041; 'ff14_damage_text0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpir'
00002610: 48 20 0b e5 str        r2, [fp, #-0x48]
00002614: 50 10 0b e5 str        r1, [fp, #-0x50]
00002618: 58 19 9f e5 ldr        r1, [pc, #0x958] ; [0x00002F78]=0x000059E1
0000261C: 5c 00 0b e5 str        r0, [fp, #-0x5c]
00002620: 8e 00 a0 e3 mov        r0, #0x8e
00002624: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000800D; 'src/lib.rs'
00002628: 54 10 0b e5 str        r1, [fp, #-0x54]
0000262C: 00 10 a0 e3 mov        r1, #0
00002630: 68 00 0b e5 str        r0, [fp, #-0x68]
00002634: 01 00 a0 e3 mov        r0, #1
00002638: 58 10 0b e5 str        r1, [fp, #-0x58]
0000263C: 64 10 0b e5 str        r1, [fp, #-0x64]
00002640: 6c 10 4b e2 sub        r1, fp, #0x6c
00002644: 6c 00 0b e5 str        r0, [fp, #-0x6c]
00002648: 35 00 4b e2 sub        r0, fp, #0x35
0000264C: 60 20 0b e5 str        r2, [fp, #-0x60]
00002650: 67 0c 00 eb bl         #0x57f4
00002654: 20 59 9f e5 ldr        r5, [pc, #0x920] ; [0x00002F7C]=0x000069E5
00002658: 50 80 80 f2 vmov.i32   q4, #0
0000265C: 11 4e 4b e2 sub        r4, fp, #0x110
00002660: 20 80 a0 e3 mov        r8, #0x20
00002664: 05 50 8f e0 add        r5, pc, r5 ; plugin+0x00009051; '0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpirit Blade IIIChar'
00002668: 00 60 a0 e3 mov        r6, #0
0000266C: 20 a0 a0 e3 mov        sl, #0x20
00002670: 00 90 a0 e3 mov        sb, #0
00002674: 04 00 a0 e1 mov        r0, r4
00002678: 00 10 a0 e3 mov        r1, #0
0000267C: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
00002680: 26 00 56 e3 cmp        r6, #0x26
00002684: 89 21 a0 e1 lsl        r2, sb, #3
00002688: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
0000268C: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
00002690: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
00002694: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
00002698: cd 8a 00 f4 vst1.64    {d8, d9}, [r0]!
0000269C: 00 10 80 e5 str        r1, [r0]
000026A0: 26 00 a0 e3 mov        r0, #0x26
000026A4: 06 00 a0 31 movlo      r0, r6
000026A8: 26 00 52 e3 cmp        r2, #0x26
000026AC: 26 10 a0 e3 mov        r1, #0x26
000026B0: 89 11 a0 31 lsllo      r1, sb, #3
000026B4: 08 10 81 e2 add        r1, r1, #8
000026B8: 89 01 51 e1 cmp        r1, sb, lsl #3
000026BC: 3f 00 00 1a bne        #0x27c0
000026C0: c0 08 9f e5 ldr        r0, [pc, #0x8c0] ; [0x00002F88]=0x0000CD88
000026C4: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
000026C8: 00 00 90 e5 ldr        r0, [r0]
000026CC: 03 00 50 e3 cmp        r0, #3
000026D0: 34 00 00 3a blo        #0x27a8
000026D4: 89 02 a0 e1 lsl        r0, sb, #5
000026D8: 00 20 a0 e3 mov        r2, #0
000026DC: a0 00 0b e5 str        r0, [fp, #-0xa0]
000026E0: 6c 70 4b e2 sub        r7, fp, #0x6c
000026E4: 04 10 a0 e1 mov        r1, r4
000026E8: 07 00 a0 e1 mov        r0, r7
000026EC: 23 11 00 eb bl         #0x6b80
000026F0: 6c 20 4b e2 sub        r2, fp, #0x6c
000026F4: 07 00 92 e8 ldm        r2, {r0, r1, r2}
000026F8: 00 00 50 e3 cmp        r0, #0
000026FC: 00 20 00 13 movwne     r2, #0
00002700: 01 10 00 13 movwne     r1, #1
00002704: 98 20 0b e5 str        r2, [fp, #-0x98]
00002708: 10 20 a0 e3 mov        r2, #0x10
0000270C: 9c 10 0b e5 str        r1, [fp, #-0x9c]
00002710: 03 10 a0 e3 mov        r1, #3
00002714: 70 08 9f e5 ldr        r0, [pc, #0x870] ; [0x00002F8C]=0x00000960
00002718: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00003080
0000271C: 88 00 0b e5 str        r0, [fp, #-0x88]
00002720: 9c 00 4b e2 sub        r0, fp, #0x9c
00002724: 8c 00 0b e5 str        r0, [fp, #-0x8c]
00002728: 60 08 9f e5 ldr        r0, [pc, #0x860] ; [0x00002F90]=0x0000CD1C
0000272C: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F450]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002730: 90 00 0b e5 str        r0, [fp, #-0x90]
00002734: a0 00 4b e2 sub        r0, fp, #0xa0
00002738: 94 00 0b e5 str        r0, [fp, #-0x94]
0000273C: 94 00 4b e2 sub        r0, fp, #0x94
00002740: 3c 00 0b e5 str        r0, [fp, #-0x3c]
00002744: 48 08 9f e5 ldr        r0, [pc, #0x848] ; [0x00002F94]=0x000069F4
00002748: 44 20 0b e5 str        r2, [fp, #-0x44]
0000274C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009148
00002750: 40 00 0b e5 str        r0, [fp, #-0x40]
00002754: 3c 08 9f e5 ldr        r0, [pc, #0x83c] ; [0x00002F98]=0x000068D9
00002758: 4c 10 0b e5 str        r1, [fp, #-0x4c]
0000275C: 0a 10 a0 e3 mov        r1, #0xa
00002760: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009041; 'ff14_damage_text0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpir'
00002764: 48 00 0b e5 str        r0, [fp, #-0x48]
00002768: 50 10 0b e5 str        r1, [fp, #-0x50]
0000276C: 28 18 9f e5 ldr        r1, [pc, #0x828] ; [0x00002F9C]=0x0000588D
00002770: 60 00 0b e5 str        r0, [fp, #-0x60]
00002774: 9a 00 a0 e3 mov        r0, #0x9a
00002778: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000800D; 'src/lib.rs'
0000277C: 68 00 0b e5 str        r0, [fp, #-0x68]
00002780: 01 00 a0 e3 mov        r0, #1
00002784: 54 10 0b e5 str        r1, [fp, #-0x54]
00002788: 00 10 a0 e3 mov        r1, #0
0000278C: 6c 00 0b e5 str        r0, [fp, #-0x6c]
00002790: 35 00 4b e2 sub        r0, fp, #0x35
00002794: 58 10 0b e5 str        r1, [fp, #-0x58]
00002798: 64 10 0b e5 str        r1, [fp, #-0x64]
0000279C: 07 10 a0 e1 mov        r1, r7
000027A0: 5c 20 0b e5 str        r2, [fp, #-0x5c]
000027A4: 12 0c 00 eb bl         #0x57f4
000027A8: 01 90 89 e2 add        sb, sb, #1
000027AC: 08 60 86 e2 add        r6, r6, #8
000027B0: 20 a0 4a e2 sub        sl, sl, #0x20
000027B4: 06 00 59 e3 cmp        sb, #6
000027B8: ad ff ff 1a bne        #0x2674
000027BC: 62 00 00 ea b          #0x294c
000027C0: 00 11 8a e0 add        r1, sl, r0, lsl #2
000027C4: c0 00 8d e2 add        r0, sp, #0xc0
000027C8: 02 31 80 e0 add        r3, r0, r2, lsl #2
000027CC: 00 20 a0 e3 mov        r2, #0
000027D0: 01 00 00 ea b          #0x27dc
000027D4: 04 10 51 e2 subs       r1, r1, #4
000027D8: 46 00 00 0a beq        #0x28f8
000027DC: 04 00 93 e4 ldr        r0, [r3], #4
000027E0: 58 70 42 e2 sub        r7, r2, #0x58
000027E4: 61 00 77 e3 cmn        r7, #0x61
000027E8: f9 ff ff 3a blo        #0x27d4
000027EC: 60 00 52 e3 cmp        r2, #0x60
000027F0: 4f 00 00 2a bhs        #0x2934
000027F4: 20 7e d5 e7 ldrb       r7, [r5, r0, lsr #28]
000027F8: 02 70 c4 e7 strb       r7, [r4, r2]
000027FC: b0 20 1b e5 ldr        r2, [fp, #-0xb0]
00002800: 01 20 82 e2 add        r2, r2, #1
00002804: b0 20 0b e5 str        r2, [fp, #-0xb0]
00002808: 5f 00 52 e3 cmp        r2, #0x5f
0000280C: 48 00 00 8a bhi        #0x2934
00002810: 50 7c e3 e7 ubfx       r7, r0, #0x18, #4
00002814: 07 70 d5 e7 ldrb       r7, [r5, r7]
00002818: 02 70 c4 e7 strb       r7, [r4, r2]
0000281C: b0 20 1b e5 ldr        r2, [fp, #-0xb0]
00002820: 01 20 82 e2 add        r2, r2, #1
00002824: b0 20 0b e5 str        r2, [fp, #-0xb0]
00002828: 5f 00 52 e3 cmp        r2, #0x5f
0000282C: 50 7a e3 97 ubfxls     r7, r0, #0x14, #4
00002830: 07 70 d5 97 ldrbls     r7, [r5, r7]
00002834: 02 70 c4 97 strbls     r7, [r4, r2]
00002838: b0 20 1b 95 ldrls      r2, [fp, #-0xb0]
0000283C: 01 20 82 92 addls      r2, r2, #1
00002840: b0 20 0b 95 strls      r2, [fp, #-0xb0]
00002844: 5f 00 52 93 cmpls      r2, #0x5f
00002848: 39 00 00 8a bhi        #0x2934
0000284C: 50 78 e3 e7 ubfx       r7, r0, #0x10, #4
00002850: 07 70 d5 e7 ldrb       r7, [r5, r7]
00002854: 02 70 c4 e7 strb       r7, [r4, r2]
00002858: b0 20 1b e5 ldr        r2, [fp, #-0xb0]
0000285C: 01 20 82 e2 add        r2, r2, #1
00002860: b0 20 0b e5 str        r2, [fp, #-0xb0]
00002864: 5f 00 52 e3 cmp        r2, #0x5f
00002868: 50 76 e3 97 ubfxls     r7, r0, #0xc, #4
0000286C: 07 70 d5 97 ldrbls     r7, [r5, r7]
00002870: 02 70 c4 97 strbls     r7, [r4, r2]
00002874: b0 20 1b 95 ldrls      r2, [fp, #-0xb0]
00002878: 01 20 82 92 addls      r2, r2, #1
0000287C: b0 20 0b 95 strls      r2, [fp, #-0xb0]
00002880: 5f 00 52 93 cmpls      r2, #0x5f
00002884: 2a 00 00 8a bhi        #0x2934
00002888: 50 74 e3 e7 ubfx       r7, r0, #8, #4
0000288C: 07 70 d5 e7 ldrb       r7, [r5, r7]
00002890: 02 70 c4 e7 strb       r7, [r4, r2]
00002894: b0 20 1b e5 ldr        r2, [fp, #-0xb0]
00002898: 01 20 82 e2 add        r2, r2, #1
0000289C: b0 20 0b e5 str        r2, [fp, #-0xb0]
000028A0: 5f 00 52 e3 cmp        r2, #0x5f
000028A4: 50 72 e3 97 ubfxls     r7, r0, #4, #4
000028A8: 07 70 d5 97 ldrbls     r7, [r5, r7]
000028AC: 02 70 c4 97 strbls     r7, [r4, r2]
000028B0: b0 20 1b 95 ldrls      r2, [fp, #-0xb0]
000028B4: 01 20 82 92 addls      r2, r2, #1
000028B8: b0 20 0b 95 strls      r2, [fp, #-0xb0]
000028BC: 5f 00 52 93 cmpls      r2, #0x5f
000028C0: 1b 00 00 8a bhi        #0x2934
000028C4: 0f 00 00 e2 and        r0, r0, #0xf
000028C8: 00 00 d5 e7 ldrb       r0, [r5, r0]
000028CC: 02 00 c4 e7 strb       r0, [r4, r2]
000028D0: b0 00 1b e5 ldr        r0, [fp, #-0xb0]
000028D4: 01 00 80 e2 add        r0, r0, #1
000028D8: b0 00 0b e5 str        r0, [fp, #-0xb0]
000028DC: 60 00 50 e3 cmp        r0, #0x60
000028E0: 92 01 00 2a bhs        #0x2f30
000028E4: 00 80 c4 e7 strb       r8, [r4, r0]
000028E8: b0 00 1b e5 ldr        r0, [fp, #-0xb0]
000028EC: 01 20 80 e2 add        r2, r0, #1
000028F0: b0 20 0b e5 str        r2, [fp, #-0xb0]
000028F4: b6 ff ff ea b          #0x27d4
000028F8: 80 06 9f e5 ldr        r0, [pc, #0x680] ; [0x00002F80]=0x0000CB50
000028FC: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00002900: 00 00 90 e5 ldr        r0, [r0]
00002904: 02 00 50 e3 cmp        r0, #2
00002908: a6 ff ff 9a bls        #0x27a8
0000290C: 89 02 a0 e1 lsl        r0, sb, #5
00002910: 61 00 52 e3 cmp        r2, #0x61
00002914: a0 00 0b e5 str        r0, [fp, #-0xa0]
00002918: 70 ff ff 3a blo        #0x26e0
0000291C: 60 36 9f e5 ldr        r3, [pc, #0x660] ; [0x00002F84]=0x0000A6EC
00002920: 02 10 a0 e1 mov        r1, r2
00002924: 00 00 a0 e3 mov        r0, #0
00002928: 60 20 a0 e3 mov        r2, #0x60
0000292C: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000D020; relocated pointer -> plugin+0x00008018
00002930: 27 0f 00 eb bl         #0x65d4
00002934: d4 36 9f e5 ldr        r3, [pc, #0x6d4] ; [0x00003010]=0x0000A6F8
00002938: 02 00 a0 e1 mov        r0, r2
0000293C: 60 10 a0 e3 mov        r1, #0x60
00002940: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000D040; relocated pointer -> plugin+0x00008018
00002944: 03 20 a0 e1 mov        r2, r3
00002948: 49 11 00 eb bl         #0x6e74
0000294C: c0 80 8d e2 add        r8, sp, #0xc0
00002950: 01 10 a0 e3 mov        r1, #1
00002954: 08 00 a0 e1 mov        r0, r8
00002958: fc f6 ff eb bl         #0x550
0000295C: 3c 26 9f e5 ldr        r2, [pc, #0x63c] ; [0x00002FA0]=0x00014930
00002960: 00 00 50 e3 cmp        r0, #0
00002964: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0001729C; BSS+0x0000729C
00002968: 56 01 00 1a bne        #0x2ec8
0000296C: a8 00 9d e5 ldr        r0, [sp, #0xa8]
00002970: ac 00 0b e5 str        r0, [fp, #-0xac]
00002974: 28 06 9f e5 ldr        r0, [pc, #0x628] ; [0x00002FA4]=0x0000C970
00002978: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000F2F0
0000297C: 04 00 90 e5 ldr        r0, [r0, #4]
00002980: 14 10 92 e5 ldr        r1, [r2, #0x14]
00002984: 01 10 40 e0 sub        r1, r0, r1
00002988: 96 00 51 e3 cmp        r1, #0x96
0000298C: 4d 01 00 3a blo        #0x2ec8
00002990: 50 00 c0 f2 vmov.i32   q8, #0
00002994: 14 00 82 e5 str        r0, [r2, #0x14]
00002998: 04 00 a0 e1 mov        r0, r4
0000299C: 00 10 a0 e3 mov        r1, #0
000029A0: 00 70 a0 e3 mov        r7, #0
000029A4: 00 60 a0 e3 mov        r6, #0
000029A8: cd 0a 40 f4 vst1.64    {d16, d17}, [r0]!
000029AC: cd 0a 40 f4 vst1.64    {d16, d17}, [r0]!
000029B0: cd 0a 40 f4 vst1.64    {d16, d17}, [r0]!
000029B4: cf 0a 40 f4 vst1.64    {d16, d17}, [r0]
000029B8: 03 00 e0 e3 mvn        r0, #3
000029BC: a8 10 8d e5 str        r1, [sp, #0xa8]
000029C0: 00 50 9d e5 ldr        r5, [sp]
000029C4: 07 21 80 e0 add        r2, r0, r7, lsl #2
000029C8: 05 00 00 ea b          #0x29e4
000029CC: 04 60 86 e2 add        r6, r6, #4
000029D0: 01 70 87 e2 add        r7, r7, #1
000029D4: 04 20 82 e2 add        r2, r2, #4
000029D8: 05 00 5a e1 cmp        sl, r5
000029DC: 00 00 50 13 cmpne      r0, #0
000029E0: 0d 00 00 1a bne        #0x2a1c
000029E4: b8 00 56 e3 cmp        r6, #0xb8
000029E8: 1a 01 00 0a beq        #0x2e58
000029EC: 06 a0 98 e7 ldr        sl, [r8, r6]
000029F0: 00 00 a0 e3 mov        r0, #0
000029F4: 01 08 5a e3 cmp        sl, #0x10000
000029F8: f3 ff ff 3a blo        #0x29cc
000029FC: 03 10 1a e2 ands       r1, sl, #3
00002A00: f1 ff ff 1a bne        #0x29cc
00002A04: 0a 00 a0 e1 mov        r0, sl
00002A08: 02 1c a0 e3 mov        r1, #0x200
00002A0C: 02 90 a0 e1 mov        sb, r2
00002A10: bb f7 ff eb bl         #0x904
00002A14: 09 20 a0 e1 mov        r2, sb
00002A18: eb ff ff ea b          #0x29cc
00002A1C: a8 90 9d e5 ldr        sb, [sp, #0xa8]
00002A20: 00 80 a0 e3 mov        r8, #0
00002A24: 9c 60 8d e5 str        r6, [sp, #0x9c]
00002A28: a0 70 8d e5 str        r7, [sp, #0xa0]
00002A2C: 98 20 8d e5 str        r2, [sp, #0x98]
00002A30: 08 61 9a e7 ldr        r6, [sl, r8, lsl #2]
00002A34: 01 08 56 e3 cmp        r6, #0x10000
00002A38: aa 00 00 3a blo        #0x2ce8
00002A3C: 03 00 16 e2 ands       r0, r6, #3
00002A40: a8 00 00 1a bne        #0x2ce8
00002A44: 08 01 a0 e1 lsl        r0, r8, #2
00002A48: 48 10 a0 e3 mov        r1, #0x48
00002A4C: a4 00 8d e5 str        r0, [sp, #0xa4]
00002A50: 06 00 a0 e1 mov        r0, r6
00002A54: aa f7 ff eb bl         #0x904
00002A58: 00 00 50 e3 cmp        r0, #0
00002A5C: 69 00 00 0a beq        #0x2c08
00002A60: 06 00 a0 e1 mov        r0, r6
00002A64: 08 10 f0 e5 ldrb       r1, [r0, #8]!
00002A68: df 10 01 e2 and        r1, r1, #0xdf
00002A6C: 41 10 41 e2 sub        r1, r1, #0x41
00002A70: 19 00 51 e3 cmp        r1, #0x19
00002A74: 63 00 00 8a bhi        #0x2c08
00002A78: 00 50 a0 e3 mov        r5, #0
00002A7C: 00 20 a0 e3 mov        r2, #0
00002A80: 02 30 d0 e7 ldrb       r3, [r0, r2]
00002A84: 00 00 53 e3 cmp        r3, #0
00002A88: 0f 00 00 0a beq        #0x2acc
00002A8C: 20 10 43 e2 sub        r1, r3, #0x20
00002A90: 5e 00 51 e3 cmp        r1, #0x5e
00002A94: 5b 00 00 8a bhi        #0x2c08
00002A98: 01 10 a0 e3 mov        r1, #1
00002A9C: 5c 00 53 e3 cmp        r3, #0x5c
00002AA0: 2f 10 43 12 subne      r1, r3, #0x2f
00002AA4: 01 70 82 e2 add        r7, r2, #1
00002AA8: 11 1f 6f 11 clzne      r1, r1
00002AAC: 02 30 c4 e7 strb       r3, [r4, r2]
00002AB0: 07 20 a0 e1 mov        r2, r7
00002AB4: a1 12 a0 11 lsrne      r1, r1, #5
00002AB8: 01 10 85 11 orrne      r1, r5, r1
00002ABC: 40 00 57 e3 cmp        r7, #0x40
00002AC0: 01 50 a0 e1 mov        r5, r1
00002AC4: ed ff ff 1a bne        #0x2a80
00002AC8: 4e 00 00 ea b          #0x2c08
00002ACC: 06 00 52 e3 cmp        r2, #6
00002AD0: 00 00 a0 e3 mov        r0, #0
00002AD4: 01 00 00 33 movwlo     r0, #1
00002AD8: 05 10 e0 e1 mvn        r1, r5
00002ADC: 00 00 81 e1 orr        r0, r1, r0
00002AE0: 01 00 10 e3 tst        r0, #1
00002AE4: 47 00 00 1a bne        #0x2c08
00002AE8: b8 04 9f e5 ldr        r0, [pc, #0x4b8] ; [0x00002FA8]=0x0000C960
00002AEC: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00002AF0: 00 00 90 e5 ldr        r0, [r0]
00002AF4: 02 00 50 e3 cmp        r0, #2
00002AF8: cc 00 00 9a bls        #0x2e30
00002AFC: 98 00 9d e5 ldr        r0, [sp, #0x98]
00002B00: 6c 50 4b e2 sub        r5, fp, #0x6c
00002B04: a4 00 0b e5 str        r0, [fp, #-0xa4]
00002B08: 04 10 a0 e1 mov        r1, r4
00002B0C: a4 00 9d e5 ldr        r0, [sp, #0xa4]
00002B10: a0 00 0b e5 str        r0, [fp, #-0xa0]
00002B14: 05 00 a0 e1 mov        r0, r5
00002B18: 18 10 00 eb bl         #0x6b80
00002B1C: 6c 20 4b e2 sub        r2, fp, #0x6c
00002B20: 07 00 92 e8 ldm        r2, {r0, r1, r2}
00002B24: 00 00 50 e3 cmp        r0, #0
00002B28: 7c 04 9f e5 ldr        r0, [pc, #0x47c] ; [0x00002FAC]=0x000067A6
00002B2C: 01 20 00 13 movwne     r2, #1
00002B30: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000092DE
00002B34: 98 20 0b e5 str        r2, [fp, #-0x98]
00002B38: 17 20 a0 e3 mov        r2, #0x17
00002B3C: 00 10 a0 11 movne      r1, r0
00002B40: 9c 10 0b e5 str        r1, [fp, #-0x9c]
00002B44: 03 10 a0 e3 mov        r1, #3
00002B48: 60 04 9f e5 ldr        r0, [pc, #0x460] ; [0x00002FB0]=0x0000052C
00002B4C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00003080
00002B50: 78 00 0b e5 str        r0, [fp, #-0x78]
00002B54: 9c 00 4b e2 sub        r0, fp, #0x9c
00002B58: 7c 00 0b e5 str        r0, [fp, #-0x7c]
00002B5C: 50 04 9f e5 ldr        r0, [pc, #0x450] ; [0x00002FB4]=0x0000C8F0
00002B60: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002B64: 80 00 0b e5 str        r0, [fp, #-0x80]
00002B68: a0 00 4b e2 sub        r0, fp, #0xa0
00002B6C: 84 00 0b e5 str        r0, [fp, #-0x84]
00002B70: 40 04 9f e5 ldr        r0, [pc, #0x440] ; [0x00002FB8]=0x0000C8D4
00002B74: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F450]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002B78: 88 00 0b e5 str        r0, [fp, #-0x88]
00002B7C: a4 00 4b e2 sub        r0, fp, #0xa4
00002B80: 8c 00 0b e5 str        r0, [fp, #-0x8c]
00002B84: 30 04 9f e5 ldr        r0, [pc, #0x430] ; [0x00002FBC]=0x0000C8BC
00002B88: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F44C]=0x00005A90; relocated pointer -> plugin+0x00005A90
00002B8C: 90 00 0b e5 str        r0, [fp, #-0x90]
00002B90: ac 00 4b e2 sub        r0, fp, #0xac
00002B94: 94 00 0b e5 str        r0, [fp, #-0x94]
00002B98: 94 00 4b e2 sub        r0, fp, #0x94
00002B9C: 3c 00 0b e5 str        r0, [fp, #-0x3c]
00002BA0: 18 04 9f e5 ldr        r0, [pc, #0x418] ; [0x00002FC0]=0x000067DF
00002BA4: 44 20 0b e5 str        r2, [fp, #-0x44]
00002BA8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000938F
00002BAC: 40 00 0b e5 str        r0, [fp, #-0x40]
00002BB0: 0c 04 9f e5 ldr        r0, [pc, #0x40c] ; [0x00002FC4]=0x000067B4
00002BB4: 4c 10 0b e5 str        r1, [fp, #-0x4c]
00002BB8: 0c 10 a0 e3 mov        r1, #0xc
00002BBC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009378; 'ff14_damage_text::probe'
00002BC0: 48 00 0b e5 str        r0, [fp, #-0x48]
00002BC4: 50 10 0b e5 str        r1, [fp, #-0x50]
00002BC8: f8 13 9f e5 ldr        r1, [pc, #0x3f8] ; [0x00002FC8]=0x000054BC
00002BCC: 60 00 0b e5 str        r0, [fp, #-0x60]
00002BD0: 8a 00 a0 e3 mov        r0, #0x8a
00002BD4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00008098; 'src/probe.rs'
00002BD8: 68 00 0b e5 str        r0, [fp, #-0x68]
00002BDC: 01 00 a0 e3 mov        r0, #1
00002BE0: 54 10 0b e5 str        r1, [fp, #-0x54]
00002BE4: 00 10 a0 e3 mov        r1, #0
00002BE8: 6c 00 0b e5 str        r0, [fp, #-0x6c]
00002BEC: 35 00 4b e2 sub        r0, fp, #0x35
00002BF0: 58 10 0b e5 str        r1, [fp, #-0x58]
00002BF4: 64 10 0b e5 str        r1, [fp, #-0x64]
00002BF8: 05 10 a0 e1 mov        r1, r5
00002BFC: 5c 20 0b e5 str        r2, [fp, #-0x5c]
00002C00: fb 0a 00 eb bl         #0x57f4
00002C04: 89 00 00 ea b          #0x2e30
00002C08: 06 00 a0 e1 mov        r0, r6
00002C0C: 80 10 a0 e3 mov        r1, #0x80
00002C10: 3b f7 ff eb bl         #0x904
00002C14: 00 00 50 e3 cmp        r0, #0
00002C18: 32 00 00 0a beq        #0x2ce8
00002C1C: a8 90 8d e5 str        sb, [sp, #0xa8]
00002C20: 00 90 a0 e3 mov        sb, #0
00002C24: 09 00 00 ea b          #0x2c50
00002C28: 06 00 52 e3 cmp        r2, #6
00002C2C: 00 10 a0 e3 mov        r1, #0
00002C30: 00 00 e0 e1 mvn        r0, r0
00002C34: 01 10 00 33 movwlo     r1, #1
00002C38: 01 00 80 e1 orr        r0, r0, r1
00002C3C: 01 00 10 e3 tst        r0, #1
00002C40: 2e 00 00 0a beq        #0x2d00
00002C44: 01 90 89 e2 add        sb, sb, #1
00002C48: 20 00 59 e3 cmp        sb, #0x20
00002C4C: 24 00 00 0a beq        #0x2ce4
00002C50: 09 51 96 e7 ldr        r5, [r6, sb, lsl #2]
00002C54: 01 08 55 e3 cmp        r5, #0x10000
00002C58: f9 ff ff 3a blo        #0x2c44
00002C5C: 03 00 15 e2 ands       r0, r5, #3
00002C60: f7 ff ff 1a bne        #0x2c44
00002C64: 05 00 a0 e1 mov        r0, r5
00002C68: 48 10 a0 e3 mov        r1, #0x48
00002C6C: 24 f7 ff eb bl         #0x904
00002C70: 00 00 50 e3 cmp        r0, #0
00002C74: f2 ff ff 0a beq        #0x2c44
00002C78: 08 00 f5 e5 ldrb       r0, [r5, #8]!
00002C7C: df 00 00 e2 and        r0, r0, #0xdf
00002C80: 41 00 40 e2 sub        r0, r0, #0x41
00002C84: 19 00 50 e3 cmp        r0, #0x19
00002C88: ed ff ff 8a bhi        #0x2c44
00002C8C: 09 c1 a0 e1 lsl        ip, sb, #2
00002C90: 00 00 a0 e3 mov        r0, #0
00002C94: 00 20 a0 e3 mov        r2, #0
00002C98: 02 30 d5 e7 ldrb       r3, [r5, r2]
00002C9C: 00 00 53 e3 cmp        r3, #0
00002CA0: e0 ff ff 0a beq        #0x2c28
00002CA4: 20 10 43 e2 sub        r1, r3, #0x20
00002CA8: 5e 00 51 e3 cmp        r1, #0x5e
00002CAC: e4 ff ff 8a bhi        #0x2c44
00002CB0: 01 10 a0 e3 mov        r1, #1
00002CB4: 5c 00 53 e3 cmp        r3, #0x5c
00002CB8: 2f 10 43 12 subne      r1, r3, #0x2f
00002CBC: 01 70 82 e2 add        r7, r2, #1
00002CC0: 11 1f 6f 11 clzne      r1, r1
00002CC4: 02 30 c4 e7 strb       r3, [r4, r2]
00002CC8: 07 20 a0 e1 mov        r2, r7
00002CCC: a1 12 a0 11 lsrne      r1, r1, #5
00002CD0: 01 10 80 11 orrne      r1, r0, r1
00002CD4: 40 00 57 e3 cmp        r7, #0x40
00002CD8: 01 00 a0 e1 mov        r0, r1
00002CDC: ed ff ff 1a bne        #0x2c98
00002CE0: d7 ff ff ea b          #0x2c44
00002CE4: a8 90 9d e5 ldr        sb, [sp, #0xa8]
00002CE8: 0b 00 59 e3 cmp        sb, #0xb
00002CEC: 75 00 00 ca bgt        #0x2ec8
00002CF0: 01 80 88 e2 add        r8, r8, #1
00002CF4: 80 00 58 e3 cmp        r8, #0x80
00002CF8: 4c ff ff 1a bne        #0x2a30
00002CFC: 4f 00 00 ea b          #0x2e40
00002D00: c4 02 9f e5 ldr        r0, [pc, #0x2c4] ; [0x00002FCC]=0x0000C748
00002D04: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00002D08: 00 00 90 e5 ldr        r0, [r0]
00002D0C: 02 00 50 e3 cmp        r0, #2
00002D10: 45 00 00 9a bls        #0x2e2c
00002D14: 98 00 9d e5 ldr        r0, [sp, #0x98]
00002D18: 6c 50 4b e2 sub        r5, fp, #0x6c
00002D1C: a8 00 0b e5 str        r0, [fp, #-0xa8]
00002D20: 04 10 a0 e1 mov        r1, r4
00002D24: a4 00 9d e5 ldr        r0, [sp, #0xa4]
00002D28: a4 00 0b e5 str        r0, [fp, #-0xa4]
00002D2C: 05 00 a0 e1 mov        r0, r5
00002D30: a0 c0 0b e5 str        ip, [fp, #-0xa0]
00002D34: 91 0f 00 eb bl         #0x6b80
00002D38: 6c 20 4b e2 sub        r2, fp, #0x6c
00002D3C: 07 00 92 e8 ldm        r2, {r0, r1, r2}
00002D40: 00 00 50 e3 cmp        r0, #0
00002D44: 84 02 9f e5 ldr        r0, [pc, #0x284] ; [0x00002FD0]=0x0000658A
00002D48: 01 20 00 13 movwne     r2, #1
00002D4C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000092DE
00002D50: 98 20 0b e5 str        r2, [fp, #-0x98]
00002D54: 17 20 a0 e3 mov        r2, #0x17
00002D58: 00 10 a0 11 movne      r1, r0
00002D5C: 9c 10 0b e5 str        r1, [fp, #-0x9c]
00002D60: 6c 02 9f e5 ldr        r0, [pc, #0x26c] ; [0x00002FD4]=0x00000314
00002D64: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00003080
00002D68: 70 00 0b e5 str        r0, [fp, #-0x70]
00002D6C: 9c 00 4b e2 sub        r0, fp, #0x9c
00002D70: 74 00 0b e5 str        r0, [fp, #-0x74]
00002D74: 5c 12 9f e5 ldr        r1, [pc, #0x25c] ; [0x00002FD8]=0x0000C6D4
00002D78: a0 00 4b e2 sub        r0, fp, #0xa0
00002D7C: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002D80: 7c 00 0b e5 str        r0, [fp, #-0x7c]
00002D84: a4 00 4b e2 sub        r0, fp, #0xa4
00002D88: 78 10 0b e5 str        r1, [fp, #-0x78]
00002D8C: 80 10 0b e5 str        r1, [fp, #-0x80]
00002D90: 03 10 a0 e3 mov        r1, #3
00002D94: 84 00 0b e5 str        r0, [fp, #-0x84]
00002D98: 3c 02 9f e5 ldr        r0, [pc, #0x23c] ; [0x00002FDC]=0x0000C6AC
00002D9C: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F450]=0x00006A30; relocated pointer -> plugin+0x00006A30
00002DA0: 88 00 0b e5 str        r0, [fp, #-0x88]
00002DA4: a8 00 4b e2 sub        r0, fp, #0xa8
00002DA8: 8c 00 0b e5 str        r0, [fp, #-0x8c]
00002DAC: 2c 02 9f e5 ldr        r0, [pc, #0x22c] ; [0x00002FE0]=0x0000C694
00002DB0: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F44C]=0x00005A90; relocated pointer -> plugin+0x00005A90
00002DB4: 90 00 0b e5 str        r0, [fp, #-0x90]
00002DB8: ac 00 4b e2 sub        r0, fp, #0xac
00002DBC: 94 00 0b e5 str        r0, [fp, #-0x94]
00002DC0: 94 00 4b e2 sub        r0, fp, #0x94
00002DC4: 3c 00 0b e5 str        r0, [fp, #-0x3c]
00002DC8: 14 02 9f e5 ldr        r0, [pc, #0x214] ; [0x00002FE4]=0x000065E5
00002DCC: 44 20 0b e5 str        r2, [fp, #-0x44]
00002DD0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000093BD
00002DD4: 40 00 0b e5 str        r0, [fp, #-0x40]
00002DD8: 08 02 9f e5 ldr        r0, [pc, #0x208] ; [0x00002FE8]=0x0000658C
00002DDC: 4c 10 0b e5 str        r1, [fp, #-0x4c]
00002DE0: 0c 10 a0 e3 mov        r1, #0xc
00002DE4: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009378; 'ff14_damage_text::probe'
00002DE8: 48 00 0b e5 str        r0, [fp, #-0x48]
00002DEC: 50 10 0b e5 str        r1, [fp, #-0x50]
00002DF0: f4 11 9f e5 ldr        r1, [pc, #0x1f4] ; [0x00002FEC]=0x00005294
00002DF4: 60 00 0b e5 str        r0, [fp, #-0x60]
00002DF8: 91 00 a0 e3 mov        r0, #0x91
00002DFC: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00008098; 'src/probe.rs'
00002E00: 68 00 0b e5 str        r0, [fp, #-0x68]
00002E04: 01 00 a0 e3 mov        r0, #1
00002E08: 54 10 0b e5 str        r1, [fp, #-0x54]
00002E0C: 00 10 a0 e3 mov        r1, #0
00002E10: 6c 00 0b e5 str        r0, [fp, #-0x6c]
00002E14: 35 00 4b e2 sub        r0, fp, #0x35
00002E18: 58 10 0b e5 str        r1, [fp, #-0x58]
00002E1C: 64 10 0b e5 str        r1, [fp, #-0x64]
00002E20: 05 10 a0 e1 mov        r1, r5
00002E24: 5c 20 0b e5 str        r2, [fp, #-0x5c]
00002E28: 71 0a 00 eb bl         #0x57f4
00002E2C: a8 90 9d e5 ldr        sb, [sp, #0xa8]
00002E30: 01 90 89 e2 add        sb, sb, #1
00002E34: 0b 00 59 e3 cmp        sb, #0xb
00002E38: ac ff ff da ble        #0x2cf0
00002E3C: 21 00 00 ea b          #0x2ec8
00002E40: a8 90 8d e5 str        sb, [sp, #0xa8]
00002E44: c0 80 8d e2 add        r8, sp, #0xc0
00002E48: 03 00 e0 e3 mvn        r0, #3
00002E4C: a0 70 9d e5 ldr        r7, [sp, #0xa0]
00002E50: 9c 60 9d e5 ldr        r6, [sp, #0x9c]
00002E54: d9 fe ff ea b          #0x29c0
00002E58: a8 00 9d e5 ldr        r0, [sp, #0xa8]
00002E5C: 00 00 50 e3 cmp        r0, #0
00002E60: 18 00 00 1a bne        #0x2ec8
00002E64: 84 01 9f e5 ldr        r0, [pc, #0x184] ; [0x00002FF0]=0x0000C5E4
00002E68: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00002E6C: 00 00 90 e5 ldr        r0, [r0]
00002E70: 03 00 50 e3 cmp        r0, #3
00002E74: 13 00 00 3a blo        #0x2ec8
00002E78: 74 01 9f e5 ldr        r0, [pc, #0x174] ; [0x00002FF4]=0x00005219
00002E7C: 74 11 9f e5 ldr        r1, [pc, #0x174] ; [0x00002FF8]=0x0000A1E0
00002E80: 74 21 9f e5 ldr        r2, [pc, #0x174] ; [0x00002FFC]=0x0000C5B8
00002E84: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000080A5
00002E88: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000D070; relocated pointer -> plugin+0x00008098
00002E8C: 02 20 9f e7 ldr        r2, [pc, r2] ; [0x0000F44C]=0x00005A90; relocated pointer -> plugin+0x00005A90
00002E90: 5c 10 0b e5 str        r1, [fp, #-0x5c]
00002E94: 17 10 a0 e3 mov        r1, #0x17
00002E98: 90 20 0b e5 str        r2, [fp, #-0x90]
00002E9C: ac 20 4b e2 sub        r2, fp, #0xac
00002EA0: 94 20 0b e5 str        r2, [fp, #-0x94]
00002EA4: 60 10 0b e5 str        r1, [fp, #-0x60]
00002EA8: 50 21 9f e5 ldr        r2, [pc, #0x150] ; [0x00003000]=0x000064BC
00002EAC: 68 10 0b e5 str        r1, [fp, #-0x68]
00002EB0: 94 10 4b e2 sub        r1, fp, #0x94
00002EB4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009378; 'ff14_damage_text::probe'
00002EB8: 64 20 0b e5 str        r2, [fp, #-0x64]
00002EBC: 6c 20 0b e5 str        r2, [fp, #-0x6c]
00002EC0: 6c 20 4b e2 sub        r2, fp, #0x6c
00002EC4: a4 f4 ff eb bl         #0x15c
00002EC8: ac 00 9d e5 ldr        r0, [sp, #0xac]
00002ECC: 30 d0 4b e2 sub        sp, fp, #0x30
00002ED0: 04 8b bd ec vpop       {d8, d9}
00002ED4: 04 d0 8d e2 add        sp, sp, #4
00002ED8: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00002EDC: 20 21 9f e5 ldr        r2, [pc, #0x120] ; [0x00003004]=0x0000A1D0
00002EE0: 01 00 a0 e1 mov        r0, r1
00002EE4: 08 10 a0 e3 mov        r1, #8
00002EE8: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D0C0; relocated pointer -> plugin+0x00008018
00002EEC: e0 0f 00 eb bl         #0x6e74
00002EF0: 1f f0 7f f5 clrex      
00002EF4: 01 00 a0 e3 mov        r0, #1
00002EF8: 01 f0 20 e3 yield      
00002EFC: 9f 1e d6 e1 ldaexb     r1, [r6]
00002F00: 00 00 51 e3 cmp        r1, #0
00002F04: 05 00 00 1a bne        #0x2f20
00002F08: 40 60 9f e5 ldr        r6, [pc, #0x40] ; [0x00002F50]=0x00014388
00002F0C: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0001729C; BSS+0x0000729C
00002F10: 90 1f c6 e1 strexb     r1, r0, [r6]
00002F14: 00 00 51 e3 cmp        r1, #0
00002F18: 6f fd ff 0a beq        #0x24dc
00002F1C: f5 ff ff ea b          #0x2ef8
00002F20: 1f f0 7f f5 clrex      
00002F24: dc 60 9f e5 ldr        r6, [pc, #0xdc] ; [0x00003008]=0x0001436C
00002F28: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0001729C; BSS+0x0000729C
00002F2C: f1 ff ff ea b          #0x2ef8
00002F30: d4 20 9f e5 ldr        r2, [pc, #0xd4] ; [0x0000300C]=0x0000A0F0
00002F34: 60 10 a0 e3 mov        r1, #0x60
00002F38: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D030; relocated pointer -> plugin+0x00008018
00002F3C: cc 0f 00 eb bl         #0x6e74
00002F40: 04 52 01 00 andeq      r5, r1, r4, lsl #4
00002F44: 0c 19 01 00 andeq      r1, r1, ip, lsl #18
00002F48: c0 cf 00 00 andeq      ip, r0, r0, asr #31
00002F4C: dc 4d 01 00 ldrdeq     r4, r5, [r1], -ip
00002F50: 88 43 01 00 andeq      r4, r1, r8, lsl #7
00002F54: c0 db 00 00 andeq      sp, r0, r0, asr #23
00002F58: cc cd 00 00 andeq      ip, r0, ip, asr #27
00002F5C: 14 cf 00 00 andeq      ip, r0, r4, lsl pc
00002F60: 75 6b 00 00 andeq      r6, r0, r5, ror fp
00002F64: d4 ce 00 00 ldrdeq     ip, sp, [r0], -r4
00002F68: b4 ce 00 00 strheq     ip, [r0], -r4
00002F6C: 94 ce 00 00 muleq      r0, r4, lr
00002F70: 68 ce 00 00 andeq      ip, r0, r8, ror #28
00002F74: 2d 6a 00 00 andeq      r6, r0, sp, lsr #20
00002F78: e1 59 00 00 andeq      r5, r0, r1, ror #19
00002F7C: e5 69 00 00 andeq      r6, r0, r5, ror #19
00002F80: 50 cb 00 00 andeq      ip, r0, r0, asr fp
00002F84: ec a6 00 00 andeq      sl, r0, ip, ror #13
00002F88: 88 cd 00 00 andeq      ip, r0, r8, lsl #27
00002F8C: 60 09 00 00 andeq      r0, r0, r0, ror #18
00002F90: 1c cd 00 00 andeq      ip, r0, ip, lsl sp
00002F94: f4 69 00 00 strdeq     r6, r7, [r0], -r4
00002F98: d9 68 00 00 ldrdeq     r6, r7, [r0], -sb
00002F9C: 8d 58 00 00 andeq      r5, r0, sp, lsl #17
00002FA0: 30 49 01 00 andeq      r4, r1, r0, lsr sb
00002FA4: 70 c9 00 00 andeq      ip, r0, r0, ror sb
00002FA8: 60 c9 00 00 andeq      ip, r0, r0, ror #18
00002FAC: a6 67 00 00 andeq      r6, r0, r6, lsr #15
00002FB0: 2c 05 00 00 andeq      r0, r0, ip, lsr #10
00002FB4: f0 c8 00 00 strdeq     ip, sp, [r0], -r0
00002FB8: d4 c8 00 00 ldrdeq     ip, sp, [r0], -r4
00002FBC: bc c8 00 00 strheq     ip, [r0], -ip
00002FC0: df 67 00 00 ldrdeq     r6, r7, [r0], -pc
00002FC4: b4 67 00 00 strheq     r6, [r0], -r4
00002FC8: bc 54 00 00 strheq     r5, [r0], -ip
00002FCC: 48 c7 00 00 andeq      ip, r0, r8, asr #14
00002FD0: 8a 65 00 00 andeq      r6, r0, sl, lsl #11
00002FD4: 14 03 00 00 andeq      r0, r0, r4, lsl r3
00002FD8: d4 c6 00 00 ldrdeq     ip, sp, [r0], -r4
00002FDC: ac c6 00 00 andeq      ip, r0, ip, lsr #13
00002FE0: 94 c6 00 00 muleq      r0, r4, r6
00002FE4: e5 65 00 00 andeq      r6, r0, r5, ror #11
00002FE8: 8c 65 00 00 andeq      r6, r0, ip, lsl #11
00002FEC: 94 52 00 00 muleq      r0, r4, r2
00002FF0: e4 c5 00 00 andeq      ip, r0, r4, ror #11
00002FF4: 19 52 00 00 andeq      r5, r0, sb, lsl r2
00002FF8: e0 a1 00 00 andeq      sl, r0, r0, ror #3
00002FFC: b8 c5 00 00 strheq     ip, [r0], -r8
00003000: bc 64 00 00 strheq     r6, [r0], -ip
00003004: d0 a1 00 00 ldrdeq     sl, fp, [r0], -r0
00003008: 6c 43 01 00 andeq      r4, r1, ip, ror #6
0000300C: f0 a0 00 00 strdeq     sl, fp, [r0], -r0
00003010: f8 a6 00 00 strdeq     sl, fp, [r0], -r8
00003014: 00 48 2d e9 push       {fp, lr}
00003018: 0d b0 a0 e1 mov        fp, sp
0000301C: 08 d0 4d e2 sub        sp, sp, #8
00003020: 01 20 a0 e1 mov        r2, r1
00003024: 28 10 9f e5 ldr        r1, [pc, #0x28] ; [0x00003054]=0x00007050
00003028: 28 30 9f e5 ldr        r3, [pc, #0x28] ; [0x00003058]=0x0000C284
0000302C: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A084; 'SetLoggerError()Failed to initialize logger'
00003030: 04 00 8d e5 str        r0, [sp, #4]
00003034: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F2C0
00003038: 00 30 8d e5 str        r3, [sp]
0000303C: 04 30 8d e2 add        r3, sp, #4
00003040: 02 00 a0 e1 mov        r0, r2
00003044: 0e 20 a0 e3 mov        r2, #0xe
00003048: b8 0b 00 eb bl         #0x5f30
0000304C: 0b d0 a0 e1 mov        sp, fp
00003050: 00 88 bd e8 pop        {fp, pc}
00003054: 50 70 00 00 andeq      r7, r0, r0, asr r0
00003058: 84 c2 00 00 andeq      ip, r0, r4, lsl #5
0000305C: 00 48 2d e9 push       {fp, lr}
00003060: 0d b0 a0 e1 mov        fp, sp
00003064: 01 00 a0 e1 mov        r0, r1
00003068: 0c 10 9f e5 ldr        r1, [pc, #0xc] ; [0x0000307C]=0x0000701A
0000306C: 02 20 a0 e3 mov        r2, #2
00003070: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A092; '()Failed to initialize logger'
00003074: 00 48 bd e8 pop        {fp, lr}
00003078: 11 0c 00 ea b          #0x60c4
0000307C: 1a 70 00 00 andeq      r7, r0, sl, lsl r0
00003080: 00 48 2d e9 push       {fp, lr}
00003084: 0d b0 a0 e1 mov        fp, sp
00003088: 01 20 a0 e1 mov        r2, r1
0000308C: d0 00 c0 e1 ldrd       r0, r1, [r0]
00003090: 00 48 bd e8 pop        {fp, lr}
00003094: 46 0d 00 ea b          #0x65b4

forge_onImGuiFreeRender:
00003098: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0000309C: 1c b0 8d e2 add        fp, sp, #0x1c
000030A0: 04 d0 4d e2 sub        sp, sp, #4
000030A4: 10 8b 2d ed vpush      {d8, d9, d10, d11, d12, d13, d14, d15}
000030A8: 92 df 4d e2 sub        sp, sp, #0x248
000030AC: a3 07 00 eb bl         #0x4f40
000030B0: 06 1a 90 ed vldr       s2, [r0, #0x18]
000030B4: a0 0a 9f ed vldr       s0, [pc, #0x280] ; [0x0000333C]=1000.0
000030B8: 30 6c 9f e5 ldr        r6, [pc, #0xc30] ; [0x00003CF0]=0x0000C228
000030BC: 00 1a 21 ee vmul.f32   s2, s2, s0
000030C0: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0000F2F0
000030C4: 04 20 86 e2 add        r2, r6, #4
000030C8: c1 1a bc ee vcvt.u32.f32 s2, s2
000030CC: 10 1a 11 ee vmov       r1, s2
000030D0: 01 00 51 e3 cmp        r1, #1
000030D4: 01 10 a0 93 movls      r1, #1
000030D8: 9f 3f 92 e1 ldrex      r3, [r2]
000030DC: 01 30 83 e0 add        r3, r3, r1
000030E0: 93 7f 82 e1 strex      r7, r3, [r2]
000030E4: 00 00 57 e3 cmp        r7, #0
000030E8: fa ff ff 1a bne        #0x30d8
000030EC: 15 10 d6 e5 ldrb       r1, [r6, #0x15]
000030F0: 00 10 c6 e5 strb       r1, [r6]
000030F4: 14 10 d6 e5 ldrb       r1, [r6, #0x14]
000030F8: 01 00 51 e3 cmp        r1, #1
000030FC: dd 02 00 1a bne        #0x3c78
00003100: 04 a0 96 e5 ldr        sl, [r6, #4]
00003104: 02 2a 90 ed vldr       s4, [r0, #8]
00003108: 03 1a 96 ed vldr       s2, [r6, #0xc]
0000310C: 0c 2a 8d ed vstr       s4, [sp, #0x30]
00003110: 03 2a 90 ed vldr       s4, [r0, #0xc]
00003114: 00 8a 21 ee vmul.f32   s16, s2, s0
00003118: 0d 2a 8d ed vstr       s4, [sp, #0x34]
0000311C: 4b 07 00 eb bl         #0x4e50
00003120: cc 9b 9f e5 ldr        sb, [pc, #0xbcc] ; [0x00003CF4]=0x00014168
00003124: c8 8a bc ee vcvt.u32.f32 s16, s16
00003128: 5c 00 8d e5 str        r0, [sp, #0x5c]
0000312C: 09 90 8f e0 add        sb, pc, sb ; plugin+0x0001729C; BSS+0x0000729C
00003130: 40 50 99 e5 ldr        r5, [sb, #0x40]
00003134: 00 00 55 e3 cmp        r5, #0
00003138: 47 00 00 0a beq        #0x325c
0000313C: 10 8a 18 ee vmov       r8, s16
00003140: 44 00 99 e5 ldr        r0, [sb, #0x44]
00003144: 00 00 50 e3 cmp        r0, #0
00003148: 49 00 00 0a beq        #0x3274
0000314C: 7b 0a 9f ed vldr       s0, [pc, #0x1ec] ; [0x00003340]=1080.0
00003150: 00 3a b6 ee vmov.f32   s6, #5.000000e-01
00003154: 0d 1a 9d ed vldr       s2, [sp, #0x34]
00003158: 02 2a 96 ed vldr       s4, [r6, #8]
0000315C: 00 0a 81 ee vdiv.f32   s0, s2, s0
00003160: 64 00 8d e5 str        r0, [sp, #0x64]
00003164: 60 50 8d e5 str        r5, [sp, #0x60]
00003168: 40 0a b4 ee vcmp.f32   s0, s0
0000316C: 74 1a 9f ed vldr       s2, [pc, #0x1d0] ; [0x00003344]=62.0
00003170: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003174: 01 1a 22 ee vmul.f32   s2, s4, s2
00003178: 43 2a b0 ee vmov.f32   s4, s6
0000317C: 43 0a b0 6e vmovvs.f32 s0, s6
00003180: 43 0a b4 ee vcmp.f32   s0, s6
00003184: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003188: 40 2a b0 ce vmovgt.f32 s4, s0
0000318C: 01 0a 22 ee vmul.f32   s0, s4, s2
00003190: 0b 0a 8d ed vstr       s0, [sp, #0x2c]
00003194: 3c 40 99 e5 ldr        r4, [sb, #0x3c]
00003198: 00 00 54 e3 cmp        r4, #0
0000319C: 4c 00 00 0a beq        #0x32d4
000031A0: 04 00 4a e0 sub        r0, sl, r4
000031A4: 08 00 50 e1 cmp        r0, r8
000031A8: 49 00 00 8a bhi        #0x32d4
000031AC: 68 00 8d e2 add        r0, sp, #0x68
000031B0: e0 10 a0 e3 mov        r1, #0xe0
000031B4: d5 10 00 eb bl         #0x7510
000031B8: 25 09 04 e3 movw       r0, #0x4925
000031BC: e3 39 05 e3 movw       r3, #0x59e3
000031C0: 92 04 42 e3 movt       r0, #0x2492 ; constant=0x24924925
000031C4: d1 38 44 e3 movt       r3, #0x48d1 ; constant=0x48D159E3; f32=428751.09375
000031C8: 94 00 81 e0 umull      r0, r1, r4, r0
000031CC: 56 75 05 e3 movw       r7, #0x5556
000031D0: d3 0d 04 e3 movw       r0, #0x4dd3
000031D4: 62 00 41 e3 movt       r0, #0x1062 ; constant=0x10624DD3
000031D8: 94 00 82 e0 umull      r0, r2, r4, r0
000031DC: 55 75 45 e3 movt       r7, #0x5555 ; constant=0x55555556
000031E0: 3c 41 8d e5 str        r4, [sp, #0x13c]
000031E4: 01 00 44 e0 sub        r0, r4, r1
000031E8: a0 00 81 e0 add        r0, r1, r0, lsr #1
000031EC: 20 11 a0 e1 lsr        r1, r0, #2
000031F0: 91 13 83 e0 umull      r1, r3, r1, r3
000031F4: 22 13 a0 e1 lsr        r1, r2, #6
000031F8: 91 17 87 e0 umull      r1, r7, r1, r7
000031FC: 23 14 a0 e1 lsr        r1, r3, #8
00003200: e1 3f a0 e3 mov        r3, #0x384
00003204: 91 03 01 e0 mul        r1, r1, r3
00003208: 01 30 a0 e3 mov        r3, #1
0000320C: 45 31 cd e5 strb       r3, [sp, #0x145]
00003210: 2a 38 a0 e3 mov        r3, #0x2a0000
00003214: 0c 31 8d e5 str        r3, [sp, #0x10c]
00003218: 1a 34 a0 e3 mov        r3, #0x1a000000
0000321C: bc 30 8d e5 str        r3, [sp, #0xbc]
00003220: 0f 30 a0 e3 mov        r3, #0xf
00003224: 20 01 61 e0 rsb        r0, r1, r0, lsr #2
00003228: 70 30 8d e5 str        r3, [sp, #0x70]
0000322C: 64 00 80 e2 add        r0, r0, #0x64
00003230: 2c 01 8d e5 str        r0, [sp, #0x12c]
00003234: 87 00 87 e0 add        r0, r7, r7, lsl #1
00003238: 22 03 60 e0 rsb        r0, r0, r2, lsr #6
0000323C: 00 00 50 e3 cmp        r0, #0
00003240: 0d 00 00 0a beq        #0x327c
00003244: 01 00 50 e3 cmp        r0, #1
00003248: 0f 00 00 1a bne        #0x328c
0000324C: 9a 09 09 e3 movw       r0, #0x999a
00003250: 99 0e 43 e3 movt       r0, #0x3e99 ; constant=0x3E99999A; f32=0.30000001192092896
00003254: 02 05 80 e2 add        r0, r0, #0x800000
00003258: 09 00 00 ea b          #0x3284
0000325C: b2 05 00 eb bl         #0x492c
00003260: 00 50 a0 e1 mov        r5, r0
00003264: 10 8a 18 ee vmov       r8, s16
00003268: 44 00 99 e5 ldr        r0, [sb, #0x44]
0000326C: 00 00 50 e3 cmp        r0, #0
00003270: b5 ff ff 1a bne        #0x314c
00003274: ac 05 00 eb bl         #0x492c
00003278: b3 ff ff ea b          #0x314c
0000327C: 9a 09 09 e3 movw       r0, #0x999a
00003280: 99 0e 43 e3 movt       r0, #0x3e99 ; constant=0x3E99999A; f32=0.30000001192092896
00003284: 40 01 8d e5 str        r0, [sp, #0x140]
00003288: 01 00 00 ea b          #0x3294
0000328C: 02 00 a0 e3 mov        r0, #2
00003290: bc 00 8d e5 str        r0, [sp, #0xbc]
00003294: 00 2a b6 ee vmov.f32   s4, #5.000000e-01
00003298: 9c 3a 9f e5 ldr        r3, [pc, #0xa9c] ; [0x00003D3C]=0x00006169
0000329C: df 0a 9f ed vldr       s0, [pc, #0x37c] ; [0x00003620]=0.44999998807907104
000032A0: 5c 00 8d e2 add        r0, sp, #0x5c
000032A4: 0d 1a 9d ed vldr       s2, [sp, #0x34]
000032A8: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00009419
000032AC: 60 10 8d e2 add        r1, sp, #0x60
000032B0: 68 20 8d e2 add        r2, sp, #0x68
000032B4: 00 1a 21 ee vmul.f32   s2, s2, s0
000032B8: 0c 0a 9d ed vldr       s0, [sp, #0x30]
000032BC: 00 80 8d e5 str        r8, [sp]
000032C0: 04 30 8d e5 str        r3, [sp, #4]
000032C4: 0a 30 a0 e1 mov        r3, sl
000032C8: 02 0a 60 ee vmul.f32   s1, s0, s4
000032CC: 0b 0a 9d ed vldr       s0, [sp, #0x2c]
000032D0: 3c f7 ff eb bl         #0xfc8
000032D4: 00 00 d6 e5 ldrb       r0, [r6]
000032D8: 00 00 50 e3 cmp        r0, #0
000032DC: 66 00 00 0a beq        #0x347c
000032E0: 38 00 99 e5 ldr        r0, [sb, #0x38]
000032E4: 10 17 02 e3 movw       r1, #0x2710
000032E8: 00 00 4a e0 sub        r0, sl, r0
000032EC: 01 00 50 e1 cmp        r0, r1
000032F0: 61 00 00 3a blo        #0x347c
000032F4: 68 50 8d e2 add        r5, sp, #0x68
000032F8: 38 a0 89 e5 str        sl, [sb, #0x38]
000032FC: 1c 40 99 e5 ldr        r4, [sb, #0x1c]
00003300: 05 00 a0 e1 mov        r0, r5
00003304: 58 f6 ff eb bl         #0xc6c
00003308: 68 00 9d e5 ldr        r0, [sp, #0x68]
0000330C: 01 00 50 e3 cmp        r0, #1
00003310: 06 00 00 1a bne        #0x3330
00003314: fc 00 9d e5 ldr        r0, [sp, #0xfc]
00003318: 00 00 50 e3 cmp        r0, #0
0000331C: 09 00 00 0a beq        #0x3348
00003320: 40 0a 9f e5 ldr        r0, [pc, #0xa40] ; [0x00003D68]=0x00006113
00003324: 08 10 a0 e3 mov        r1, #8
00003328: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009443; 'fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not yet determinedcamera:'
0000332C: 08 00 00 ea b          #0x3354
00003330: c4 09 9f e5 ldr        r0, [pc, #0x9c4] ; [0x00003CFC]=0x000060F3
00003334: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000942F; 'noneaddrtrue(..)    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not y'
00003338: 04 00 00 ea b          #0x3350
0000333C: 00 00 7a 44 ldrbtmi    r0, [sl], #-0
00003340: 00 00 87 44 strmi      r0, [r7], #0
00003344: 00 00 78 42 rsbsmi     r0, r8, #0
00003348: a8 09 9f e5 ldr        r0, [pc, #0x9a8] ; [0x00003CF8]=0x000060D7
0000334C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000942B; 'mainnoneaddrtrue(..)    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: n'
00003350: 04 10 a0 e3 mov        r1, #4
00003354: 98 10 0b e5 str        r1, [fp, #-0x98]
00003358: 9c 00 0b e5 str        r0, [fp, #-0x9c]
0000335C: 9c 09 9f e5 ldr        r0, [pc, #0x99c] ; [0x00003D00]=0x0000C0EC
00003360: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00003364: 00 00 90 e5 ldr        r0, [r0]
00003368: 02 00 50 e3 cmp        r0, #2
0000336C: 42 00 00 9a bls        #0x347c
00003370: 28 00 99 e5 ldr        r0, [sb, #0x28]
00003374: c4 60 4b e2 sub        r6, fp, #0xc4
00003378: ac 00 0b e5 str        r0, [fp, #-0xac]
0000337C: 18 00 99 e5 ldr        r0, [sb, #0x18]
00003380: a8 00 0b e5 str        r0, [fp, #-0xa8]
00003384: 24 08 a0 e1 lsr        r0, r4, #0x10
00003388: a4 00 0b e5 str        r0, [fp, #-0xa4]
0000338C: 74 00 ff e6 uxth       r0, r4
00003390: a0 00 0b e5 str        r0, [fp, #-0xa0]
00003394: 24 00 99 e5 ldr        r0, [sb, #0x24]
00003398: cc 00 0b e5 str        r0, [fp, #-0xcc]
0000339C: 2c 30 99 e5 ldr        r3, [sb, #0x2c]
000033A0: 5c 79 9f e5 ldr        r7, [pc, #0x95c] ; [0x00003D04]=0xFFFFFCCC
000033A4: 5c 29 9f e5 ldr        r2, [pc, #0x95c] ; [0x00003D08]=0x00004EBC
000033A8: 5c 09 9f e5 ldr        r0, [pc, #0x95c] ; [0x00003D0C]=0x0000603D
000033AC: 07 70 8f e0 add        r7, pc, r7 ; plugin+0x00003080
000033B0: 58 19 9f e5 ldr        r1, [pc, #0x958] ; [0x00003D10]=0x00004D0F
000033B4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00008278
000033B8: c4 30 0b e5 str        r3, [fp, #-0xc4]
000033BC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009401; 'ff14_damage_text::render'
000033C0: 4c 39 9f e5 ldr        r3, [pc, #0x94c] ; [0x00003D14]=0x0000C078
000033C4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000080DB; 'src/render.rs'
000033C8: 03 30 9f e7 ldr        r3, [pc, r3] ; [0x0000F448]=0x00005934; relocated pointer -> plugin+0x00005934
000033CC: 98 60 8d e5 str        r6, [sp, #0x98]
000033D0: cc 60 4b e2 sub        r6, fp, #0xcc
000033D4: 90 60 8d e5 str        r6, [sp, #0x90]
000033D8: a0 60 4b e2 sub        r6, fp, #0xa0
000033DC: 88 60 8d e5 str        r6, [sp, #0x88]
000033E0: a4 60 4b e2 sub        r6, fp, #0xa4
000033E4: 9c 30 8d e5 str        r3, [sp, #0x9c]
000033E8: 94 30 8d e5 str        r3, [sp, #0x94]
000033EC: 8c 30 8d e5 str        r3, [sp, #0x8c]
000033F0: 84 30 8d e5 str        r3, [sp, #0x84]
000033F4: 80 60 8d e5 str        r6, [sp, #0x80]
000033F8: 18 69 9f e5 ldr        r6, [pc, #0x918] ; [0x00003D18]=0x0000C054
000033FC: 06 60 9f e7 ldr        r6, [pc, r6] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
00003400: 6c 01 8d e5 str        r0, [sp, #0x16c]
00003404: 54 01 8d e5 str        r0, [sp, #0x154]
00003408: 6a 01 00 e3 movw       r0, #0x16a
0000340C: 6c 30 8d e5 str        r3, [sp, #0x6c]
00003410: ac 30 4b e2 sub        r3, fp, #0xac
00003414: 60 11 8d e5 str        r1, [sp, #0x160]
00003418: 00 10 a0 e3 mov        r1, #0
0000341C: 4c 01 8d e5 str        r0, [sp, #0x14c]
00003420: 01 00 a0 e3 mov        r0, #1
00003424: 68 30 8d e5 str        r3, [sp, #0x68]
00003428: 03 30 a0 e3 mov        r3, #3
0000342C: 48 01 8d e5 str        r0, [sp, #0x148]
00003430: 65 00 4b e2 sub        r0, fp, #0x65
00003434: 5c 11 8d e5 str        r1, [sp, #0x15c]
00003438: 50 11 8d e5 str        r1, [sp, #0x150]
0000343C: 52 1f 8d e2 add        r1, sp, #0x148
00003440: 74 21 8d e5 str        r2, [sp, #0x174]
00003444: 18 20 a0 e3 mov        r2, #0x18
00003448: 68 31 8d e5 str        r3, [sp, #0x168]
0000344C: 0d 30 a0 e3 mov        r3, #0xd
00003450: 7c 60 8d e5 str        r6, [sp, #0x7c]
00003454: a8 60 4b e2 sub        r6, fp, #0xa8
00003458: 74 70 8d e5 str        r7, [sp, #0x74]
0000345C: 9c 70 4b e2 sub        r7, fp, #0x9c
00003460: 78 60 8d e5 str        r6, [sp, #0x78]
00003464: 70 70 8d e5 str        r7, [sp, #0x70]
00003468: 78 51 8d e5 str        r5, [sp, #0x178]
0000346C: 70 21 8d e5 str        r2, [sp, #0x170]
00003470: 64 31 8d e5 str        r3, [sp, #0x164]
00003474: 58 21 8d e5 str        r2, [sp, #0x158]
00003478: dd 08 00 eb bl         #0x57f4
0000347C: 01 00 d9 e5 ldrb       r0, [sb, #1]
00003480: 00 00 50 e3 cmp        r0, #0
00003484: 44 00 00 1a bne        #0x359c
00003488: 68 50 8d e2 add        r5, sp, #0x68
0000348C: 05 00 a0 e1 mov        r0, r5
00003490: f5 f5 ff eb bl         #0xc6c
00003494: 68 00 9d e5 ldr        r0, [sp, #0x68]
00003498: 00 00 50 e3 cmp        r0, #0
0000349C: 3e 00 00 0a beq        #0x359c
000034A0: 04 10 85 e2 add        r1, r5, #4
000034A4: 52 5f 8d e2 add        r5, sp, #0x148
000034A8: 90 20 a0 e3 mov        r2, #0x90
000034AC: 05 00 a0 e1 mov        r0, r5
000034B0: f0 0f 00 eb bl         #0x7478
000034B4: 01 00 a0 e3 mov        r0, #1
000034B8: fc 30 9d e5 ldr        r3, [sp, #0xfc]
000034BC: 01 00 c9 e5 strb       r0, [sb, #1]
000034C0: 54 18 9f e5 ldr        r1, [pc, #0x854] ; [0x00003D1C]=0x0000BF88
000034C4: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
000034C8: 00 10 91 e5 ldr        r1, [r1]
000034CC: 03 00 51 e3 cmp        r1, #3
000034D0: 31 00 00 3a blo        #0x359c
000034D4: 44 78 9f e5 ldr        r7, [pc, #0x844] ; [0x00003D20]=0x00005F3B
000034D8: 00 00 53 e3 cmp        r3, #0
000034DC: 40 68 9f e5 ldr        r6, [pc, #0x840] ; [0x00003D24]=0xFFFFFB68
000034E0: 08 40 a0 e3 mov        r4, #8
000034E4: 3c e8 9f e5 ldr        lr, [pc, #0x83c] ; [0x00003D28]=0x00004C41
000034E8: 07 70 8f e0 add        r7, pc, r7 ; plugin+0x0000942B; 'mainnoneaddrtrue(..)    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: n'
000034EC: 38 18 9f e5 ldr        r1, [pc, #0x838] ; [0x00003D2C]=0x00005EF9
000034F0: 04 40 00 03 movweq     r4, #4
000034F4: 34 c8 9f e5 ldr        ip, [pc, #0x834] ; [0x00003D30]=0x00004BCB
000034F8: 8c 30 85 e2 add        r3, r5, #0x8c
000034FC: 30 28 9f e5 ldr        r2, [pc, #0x830] ; [0x00003D34]=0x00005F2F
00003500: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009401; 'ff14_damage_text::render'
00003504: c8 40 0b e5 str        r4, [fp, #-0xc8]
00003508: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x000080DB; 'src/render.rs'
0000350C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009443; 'fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not yet determinedcamera:'
00003510: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x00003080
00003514: 07 20 a0 01 moveq      r2, r7
00003518: 0e e0 8f e0 add        lr, pc, lr ; plugin+0x00008161
0000351C: cc 20 0b e5 str        r2, [fp, #-0xcc]
00003520: 10 28 9f e5 ldr        r2, [pc, #0x810] ; [0x00003D38]=0x0000BF1C
00003524: 02 20 9f e7 ldr        r2, [pc, r2] ; [0x0000F448]=0x00005934; relocated pointer -> plugin+0x00005934
00003528: b0 20 0b e5 str        r2, [fp, #-0xb0]
0000352C: b8 20 0b e5 str        r2, [fp, #-0xb8]
00003530: 88 20 85 e2 add        r2, r5, #0x88
00003534: b4 30 0b e5 str        r3, [fp, #-0xb4]
00003538: 03 30 a0 e3 mov        r3, #3
0000353C: bc 20 0b e5 str        r2, [fp, #-0xbc]
00003540: cc 20 4b e2 sub        r2, fp, #0xcc
00003544: c4 20 0b e5 str        r2, [fp, #-0xc4]
00003548: c4 20 4b e2 sub        r2, fp, #0xc4
0000354C: 7c 30 0b e5 str        r3, [fp, #-0x7c]
00003550: 0d 30 a0 e3 mov        r3, #0xd
00003554: 84 c0 0b e5 str        ip, [fp, #-0x84]
00003558: 90 c0 4b e2 sub        ip, fp, #0x90
0000355C: 6c 20 0b e5 str        r2, [fp, #-0x6c]
00003560: 18 20 a0 e3 mov        r2, #0x18
00003564: 80 30 0b e5 str        r3, [fp, #-0x80]
00003568: 00 30 a0 e3 mov        r3, #0
0000356C: 78 10 0b e5 str        r1, [fp, #-0x78]
00003570: 0e 00 8c e8 stm        ip, {r1, r2, r3}
00003574: 1e 11 00 e3 movw       r1, #0x11e
00003578: 98 10 0b e5 str        r1, [fp, #-0x98]
0000357C: 9c 10 4b e2 sub        r1, fp, #0x9c
00003580: 9c 00 0b e5 str        r0, [fp, #-0x9c]
00003584: 65 00 4b e2 sub        r0, fp, #0x65
00003588: c0 60 0b e5 str        r6, [fp, #-0xc0]
0000358C: 70 e0 0b e5 str        lr, [fp, #-0x70]
00003590: 74 20 0b e5 str        r2, [fp, #-0x74]
00003594: 94 30 0b e5 str        r3, [fp, #-0x94]
00003598: 95 08 00 eb bl         #0x57f4
0000359C: 9f 0e d9 e1 ldaexb     r0, [sb]
000035A0: 00 00 50 e3 cmp        r0, #0
000035A4: c3 01 00 1a bne        #0x3cb8
000035A8: 01 00 a0 e3 mov        r0, #1
000035AC: 90 1f c9 e1 strexb     r1, r0, [sb]
000035B0: 00 00 51 e3 cmp        r1, #0
000035B4: c0 01 00 1a bne        #0x3cbc
000035B8: 80 47 9f e5 ldr        r4, [pc, #0x780] ; [0x00003D40]=0x0000CAE0
000035BC: 00 60 a0 e3 mov        r6, #0
000035C0: 7c 57 9f e5 ldr        r5, [pc, #0x77c] ; [0x00003D44]=0x000104C8
000035C4: 00 70 a0 e3 mov        r7, #0
000035C8: 04 40 8f e0 add        r4, pc, r4 ; plugin+0x000100B0; BSS+0x000000B0
000035CC: 05 50 8f e0 add        r5, pc, r5 ; plugin+0x00013A9C; BSS+0x00003A9C
000035D0: 02 00 00 ea b          #0x35e0
000035D4: e0 70 47 e2 sub        r7, r7, #0xe0
000035D8: 0e 0b 77 e3 cmn        r7, #0x3800
000035DC: 10 00 00 0a beq        #0x3624
000035E0: 07 10 44 e0 sub        r1, r4, r7
000035E4: c4 00 91 e5 ldr        r0, [r1, #0xc4]
000035E8: 01 00 50 e3 cmp        r0, #1
000035EC: f8 ff ff ba blt        #0x35d4
000035F0: d4 00 91 e5 ldr        r0, [r1, #0xd4]
000035F4: 00 00 4a e0 sub        r0, sl, r0
000035F8: 08 00 50 e1 cmp        r0, r8
000035FC: f4 ff ff 8a bhi        #0x35d4
00003600: 3f 00 56 e3 cmp        r6, #0x3f
00003604: a6 01 00 8a bhi        #0x3ca4
00003608: 86 01 66 e0 rsb        r0, r6, r6, lsl #3
0000360C: e0 20 a0 e3 mov        r2, #0xe0
00003610: 80 02 85 e0 add        r0, r5, r0, lsl #5
00003614: 97 0f 00 eb bl         #0x7478
00003618: 01 60 86 e2 add        r6, r6, #1
0000361C: ec ff ff ea b          #0x35d4
00003620: 66 66 e6 3e cdplo      p6, #0xe, c6, c6, c6, #3
00003624: 00 00 a0 e3 mov        r0, #0
00003628: 00 00 56 e3 cmp        r6, #0
0000362C: 90 fc c9 e1 stlb       r0, [sb]
00003630: 90 01 00 0a beq        #0x3c78
00003634: 68 00 8d e2 add        r0, sp, #0x68
00003638: 8b f5 ff eb bl         #0xc6c
0000363C: 68 00 9d e5 ldr        r0, [sp, #0x68]
00003640: 01 00 50 e3 cmp        r0, #1
00003644: 85 01 00 1a bne        #0x3c60
00003648: 41 00 56 e3 cmp        r6, #0x41
0000364C: 8d 01 00 2a bhs        #0x3c88
00003650: 39 0a 9d ed vldr       s0, [sp, #0xe4]
00003654: 86 01 66 e0 rsb        r0, r6, r6, lsl #3
00003658: 38 4a dd ed vldr       s9, [sp, #0xe0]
0000365C: 60 60 8d e2 add        r6, sp, #0x60
00003660: 0e 0a 8d ed vstr       s0, [sp, #0x38]
00003664: 80 72 85 e0 add        r7, r5, r0, lsl #5
00003668: 36 0a 9d ed vldr       s0, [sp, #0xd8]
0000366C: 00 40 a0 e3 mov        r4, #0
00003670: 37 5a dd ed vldr       s11, [sp, #0xdc]
00003674: 01 30 a0 e3 mov        r3, #1
00003678: 13 0a 8d ed vstr       s0, [sp, #0x4c]
0000367C: 34 0a 9d ed vldr       s0, [sp, #0xd0]
00003680: 32 6a dd ed vldr       s13, [sp, #0xc8]
00003684: 0a 0a 8d ed vstr       s0, [sp, #0x28]
00003688: 33 0a 9d ed vldr       s0, [sp, #0xcc]
0000368C: 1b 7a dd ed vldr       s15, [sp, #0x6c]
00003690: 09 0a 8d ed vstr       s0, [sp, #0x24]
00003694: 31 0a 9d ed vldr       s0, [sp, #0xc4]
00003698: 3a ca 9d ed vldr       s24, [sp, #0xe8]
0000369C: 04 0a 8d ed vstr       s0, [sp, #0x10]
000036A0: 30 0a 9d ed vldr       s0, [sp, #0xc0]
000036A4: 1c fa dd ed vldr       s31, [sp, #0x70]
000036A8: 12 0a 8d ed vstr       s0, [sp, #0x48]
000036AC: 2f 0a 9d ed vldr       s0, [sp, #0xbc]
000036B0: 1d 9a 9d ed vldr       s18, [sp, #0x74]
000036B4: 11 0a 8d ed vstr       s0, [sp, #0x44]
000036B8: 2e 0a 9d ed vldr       s0, [sp, #0xb8]
000036BC: 1e 8a 9d ed vldr       s16, [sp, #0x78]
000036C0: 14 0a 8d ed vstr       s0, [sp, #0x50]
000036C4: 2d 0a 9d ed vldr       s0, [sp, #0xb4]
000036C8: 2a aa dd ed vldr       s21, [sp, #0xa8]
000036CC: 03 0a 8d ed vstr       s0, [sp, #0xc]
000036D0: 2c 0a 9d ed vldr       s0, [sp, #0xb0]
000036D4: 29 da 9d ed vldr       s26, [sp, #0xa4]
000036D8: 10 0a 8d ed vstr       s0, [sp, #0x40]
000036DC: 2b 0a 9d ed vldr       s0, [sp, #0xac]
000036E0: 28 da dd ed vldr       s27, [sp, #0xa0]
000036E4: 0f 0a 8d ed vstr       s0, [sp, #0x3c]
000036E8: 25 0a 9d ed vldr       s0, [sp, #0x94]
000036EC: 27 aa 9d ed vldr       s20, [sp, #0x9c]
000036F0: 16 0a 8d ed vstr       s0, [sp, #0x58]
000036F4: 20 0a 9d ed vldr       s0, [sp, #0x80]
000036F8: 26 ca dd ed vldr       s25, [sp, #0x98]
000036FC: 24 8a dd ed vldr       s17, [sp, #0x90]
00003700: 23 ea 9d ed vldr       s28, [sp, #0x8c]
00003704: 22 fa 9d ed vldr       s30, [sp, #0x88]
00003708: 21 ba dd ed vldr       s23, [sp, #0x84]
0000370C: 1f ea dd ed vldr       s29, [sp, #0x7c]
00003710: 15 0a 8d ed vstr       s0, [sp, #0x54]
00003714: 08 4a cd ed vstr       s9, [sp, #0x20]
00003718: 07 5a cd ed vstr       s11, [sp, #0x1c]
0000371C: 06 6a cd ed vstr       s13, [sp, #0x18]
00003720: 05 7a cd ed vstr       s15, [sp, #0x14]
00003724: 02 00 00 ea b          #0x3734
00003728: e0 50 85 e2 add        r5, r5, #0xe0
0000372C: 07 00 55 e1 cmp        r5, r7
00003730: 50 01 00 0a beq        #0x3c78
00003734: 2f 5a 95 ed vldr       s10, [r5, #0xbc]
00003738: 15 3a 9d ed vldr       s6, [sp, #0x54]
0000373C: 2e 2a 95 ed vldr       s4, [r5, #0xb8]
00003740: 05 4a 23 ee vmul.f32   s8, s6, s10
00003744: 30 0a 95 ed vldr       s0, [r5, #0xc0]
00003748: 16 3a 9d ed vldr       s6, [sp, #0x58]
0000374C: 82 1a 27 ee vmul.f32   s2, s15, s4
00003750: 34 00 99 e5 ldr        r0, [sb, #0x34]
00003754: 00 3a 23 ee vmul.f32   s6, s6, s0
00003758: 01 00 50 e3 cmp        r0, #1
0000375C: 28 00 00 0a beq        #0x3804
00003760: 02 00 50 e3 cmp        r0, #2
00003764: 64 00 00 1a bne        #0x38fc
00003768: 82 4a 0e ee vmla.f32   s8, s29, s4
0000376C: 85 1a 0f ee vmla.f32   s2, s31, s10
00003770: 85 6a 28 ee vmul.f32   s12, s17, s10
00003774: 80 4a 0b ee vmla.f32   s8, s23, s0
00003778: 00 1a 09 ee vmla.f32   s2, s18, s0
0000377C: 85 5a 2d ee vmul.f32   s10, s27, s10
00003780: 02 6a 0e ee vmla.f32   s12, s28, s4
00003784: 04 4a 3f ee vadd.f32   s8, s30, s8
00003788: 02 5a 0a ee vmla.f32   s10, s20, s4
0000378C: 03 2a 36 ee vadd.f32   s4, s12, s6
00003790: 01 3a 38 ee vadd.f32   s6, s16, s2
00003794: 84 1a 24 ee vmul.f32   s2, s9, s8
00003798: 00 5a 0d ee vmla.f32   s10, s26, s0
0000379C: 83 1a 05 ee vmla.f32   s2, s11, s6
000037A0: 82 2a 3c ee vadd.f32   s4, s25, s4
000037A4: 85 0a 3a ee vadd.f32   s0, s21, s10
000037A8: 0e 5a 9d ed vldr       s10, [sp, #0x38]
000037AC: 02 1a 05 ee vmla.f32   s2, s10, s4
000037B0: eb 5a 9f ed vldr       s10, [pc, #0x3ac] ; [0x00003B64]=9.999999747378752e-05
000037B4: 00 1a 0c ee vmla.f32   s2, s24, s0
000037B8: 45 1a b4 ee vcmp.f32   s2, s10
000037BC: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
000037C0: c9 00 00 da ble        #0x3aec
000037C4: 12 5a 9d ed vldr       s10, [sp, #0x48]
000037C8: 10 6a 9d ed vldr       s12, [sp, #0x40]
000037CC: 04 5a 25 ee vmul.f32   s10, s10, s8
000037D0: 04 4a 26 ee vmul.f32   s8, s12, s8
000037D4: 11 6a 9d ed vldr       s12, [sp, #0x44]
000037D8: 03 5a 06 ee vmla.f32   s10, s12, s6
000037DC: 0f 6a 9d ed vldr       s12, [sp, #0x3c]
000037E0: 03 4a 06 ee vmla.f32   s8, s12, s6
000037E4: 04 3a 9d ed vldr       s6, [sp, #0x10]
000037E8: 02 5a 03 ee vmla.f32   s10, s6, s4
000037EC: 03 3a 9d ed vldr       s6, [sp, #0xc]
000037F0: 02 4a 03 ee vmla.f32   s8, s6, s4
000037F4: 14 2a 9d ed vldr       s4, [sp, #0x50]
000037F8: 80 5a 06 ee vmla.f32   s10, s13, s0
000037FC: 00 4a 02 ee vmla.f32   s8, s4, s0
00003800: 25 00 00 ea b          #0x389c
00003804: 82 4a 0f ee vmla.f32   s8, s31, s4
00003808: 85 1a 0e ee vmla.f32   s2, s29, s10
0000380C: 85 6a 2b ee vmul.f32   s12, s23, s10
00003810: 80 4a 08 ee vmla.f32   s8, s17, s0
00003814: 00 1a 0e ee vmla.f32   s2, s28, s0
00003818: 05 5a 2f ee vmul.f32   s10, s30, s10
0000381C: 02 6a 09 ee vmla.f32   s12, s18, s4
00003820: 84 4a 3d ee vadd.f32   s8, s27, s8
00003824: 02 5a 08 ee vmla.f32   s10, s16, s4
00003828: 03 2a 36 ee vadd.f32   s4, s12, s6
0000382C: 01 3a 3a ee vadd.f32   s6, s20, s2
00003830: 84 1a 26 ee vmul.f32   s2, s13, s8
00003834: 80 5a 0c ee vmla.f32   s10, s25, s0
00003838: 14 0a 9d ed vldr       s0, [sp, #0x50]
0000383C: 02 2a 3d ee vadd.f32   s4, s26, s4
00003840: 03 1a 00 ee vmla.f32   s2, s0, s6
00003844: 85 0a 3a ee vadd.f32   s0, s21, s10
00003848: 13 5a 9d ed vldr       s10, [sp, #0x4c]
0000384C: 02 1a 05 ee vmla.f32   s2, s10, s4
00003850: c3 5a 9f ed vldr       s10, [pc, #0x30c] ; [0x00003B64]=9.999999747378752e-05
00003854: 00 1a 0c ee vmla.f32   s2, s24, s0
00003858: 45 1a b4 ee vcmp.f32   s2, s10
0000385C: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003860: a1 00 00 da ble        #0x3aec
00003864: 12 5a 9d ed vldr       s10, [sp, #0x48]
00003868: 11 6a 9d ed vldr       s12, [sp, #0x44]
0000386C: 04 5a 25 ee vmul.f32   s10, s10, s8
00003870: 04 4a 26 ee vmul.f32   s8, s12, s8
00003874: 10 6a 9d ed vldr       s12, [sp, #0x40]
00003878: 03 5a 06 ee vmla.f32   s10, s12, s6
0000387C: 0f 6a 9d ed vldr       s12, [sp, #0x3c]
00003880: 03 4a 06 ee vmla.f32   s8, s12, s6
00003884: 0a 3a 9d ed vldr       s6, [sp, #0x28]
00003888: 02 5a 03 ee vmla.f32   s10, s6, s4
0000388C: 09 3a 9d ed vldr       s6, [sp, #0x24]
00003890: 02 4a 03 ee vmla.f32   s8, s6, s4
00003894: 80 5a 04 ee vmla.f32   s10, s9, s0
00003898: 80 4a 05 ee vmla.f32   s8, s11, s0
0000389C: 01 9a c5 ee vdiv.f32   s19, s10, s2
000038A0: 01 ba 84 ee vdiv.f32   s22, s8, s2
000038A4: 90 0a 19 ee vmov       r0, s19
000038A8: fc 1a 9f ed vldr       s2, [pc, #0x3f0] ; [0x00003CA0]=1.600000023841858
000038AC: 10 1a 1b ee vmov       r1, s22
000038B0: e9 0a b0 ee vabs.f32   s0, s19
000038B4: 41 0a b4 ee vcmp.f32   s0, s2
000038B8: 80 00 a0 e1 lsl        r0, r0, #1
000038BC: ff 04 50 e3 cmp        r0, #0xff000000
000038C0: 00 00 a0 e3 mov        r0, #0
000038C4: 81 10 a0 e1 lsl        r1, r1, #1
000038C8: 01 00 00 33 movwlo     r0, #1
000038CC: ff 04 51 e3 cmp        r1, #0xff000000
000038D0: 00 10 a0 e3 mov        r1, #0
000038D4: 01 10 00 33 movwlo     r1, #1
000038D8: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
000038DC: cb 0a b0 4e vabsmi.f32 s0, s22
000038E0: 41 0a b4 4e vcmpmi.f32 s0, s2
000038E4: 10 fa f1 4e vmrsmi     apsr_nzcv, fpscr
000038E8: 7f 00 00 5a bpl        #0x3aec
000038EC: 00 00 51 e3 cmp        r1, #0
000038F0: 00 00 50 13 cmpne      r0, #0
000038F4: bd 00 00 1a bne        #0x3bf0
000038F8: 7b 00 00 ea b          #0x3aec
000038FC: 44 6a b0 ee vmov.f32   s12, s8
00003900: 41 0a f0 ee vmov.f32   s1, s2
00003904: 85 7a 2b ee vmul.f32   s14, s23, s10
00003908: 05 3a 6f ee vmul.f32   s7, s30, s10
0000390C: 82 6a 0f ee vmla.f32   s12, s31, s4
00003910: 85 0a 4e ee vmla.f32   s1, s29, s10
00003914: 02 7a 09 ee vmla.f32   s14, s18, s4
00003918: 02 3a 48 ee vmla.f32   s7, s16, s4
0000391C: 80 6a 08 ee vmla.f32   s12, s17, s0
00003920: 00 0a 4e ee vmla.f32   s1, s28, s0
00003924: 80 3a 4c ee vmla.f32   s7, s25, s0
00003928: 86 1a 7d ee vadd.f32   s3, s27, s12
0000392C: 03 7a 37 ee vadd.f32   s14, s14, s6
00003930: 20 2a 7a ee vadd.f32   s5, s20, s1
00003934: a1 6a 26 ee vmul.f32   s12, s13, s3
00003938: 07 0a 7d ee vadd.f32   s1, s26, s14
0000393C: 14 7a 9d ed vldr       s14, [sp, #0x50]
00003940: 22 6a 07 ee vmla.f32   s12, s14, s5
00003944: a3 7a 3a ee vadd.f32   s14, s21, s7
00003948: 13 3a dd ed vldr       s7, [sp, #0x4c]
0000394C: a0 6a 03 ee vmla.f32   s12, s7, s1
00003950: e4 3a df ed vldr       s7, [pc, #0x390] ; [0x00003CE8]=9.999999747378752e-05
00003954: 07 6a 0c ee vmla.f32   s12, s24, s14
00003958: 63 6a b4 ee vcmp.f32   s12, s7
0000395C: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003960: 24 00 00 da ble        #0x39f8
00003964: 12 3a dd ed vldr       s7, [sp, #0x48]
00003968: 11 ba 9d ed vldr       s22, [sp, #0x44]
0000396C: a1 3a 63 ee vmul.f32   s7, s7, s3
00003970: 21 1a 6b ee vmul.f32   s3, s22, s3
00003974: 10 ba 9d ed vldr       s22, [sp, #0x40]
00003978: 22 3a 4b ee vmla.f32   s7, s22, s5
0000397C: 0f ba 9d ed vldr       s22, [sp, #0x3c]
00003980: 22 1a 4b ee vmla.f32   s3, s22, s5
00003984: 0a 2a dd ed vldr       s5, [sp, #0x28]
00003988: a0 3a 42 ee vmla.f32   s7, s5, s1
0000398C: 09 2a dd ed vldr       s5, [sp, #0x24]
00003990: a0 1a 42 ee vmla.f32   s3, s5, s1
00003994: 87 3a 44 ee vmla.f32   s7, s9, s14
00003998: 87 1a 45 ee vmla.f32   s3, s11, s14
0000399C: d2 7a 9f ed vldr       s14, [pc, #0x348] ; [0x00003CEC]=1.600000023841858
000039A0: 86 9a c3 ee vdiv.f32   s19, s7, s12
000039A4: 86 ba 81 ee vdiv.f32   s22, s3, s12
000039A8: 90 0a 19 ee vmov       r0, s19
000039AC: 10 1a 1b ee vmov       r1, s22
000039B0: e9 6a b0 ee vabs.f32   s12, s19
000039B4: 47 6a b4 ee vcmp.f32   s12, s14
000039B8: 80 00 a0 e1 lsl        r0, r0, #1
000039BC: ff 04 50 e3 cmp        r0, #0xff000000
000039C0: 00 00 a0 e3 mov        r0, #0
000039C4: 81 10 a0 e1 lsl        r1, r1, #1
000039C8: 01 00 00 33 movwlo     r0, #1
000039CC: ff 04 51 e3 cmp        r1, #0xff000000
000039D0: 00 10 a0 e3 mov        r1, #0
000039D4: 01 10 00 33 movwlo     r1, #1
000039D8: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
000039DC: cb 6a b0 4e vabsmi.f32 s12, s22
000039E0: 47 6a b4 4e vcmpmi.f32 s12, s14
000039E4: 10 fa f1 4e vmrsmi     apsr_nzcv, fpscr
000039E8: 02 00 00 5a bpl        #0x39f8
000039EC: 00 00 51 e3 cmp        r1, #0
000039F0: 00 00 50 13 cmpne      r0, #0
000039F4: 43 00 00 1a bne        #0x3b08
000039F8: 82 4a 0e ee vmla.f32   s8, s29, s4
000039FC: 85 1a 0f ee vmla.f32   s2, s31, s10
00003A00: 85 6a 28 ee vmul.f32   s12, s17, s10
00003A04: 80 4a 0b ee vmla.f32   s8, s23, s0
00003A08: 00 1a 09 ee vmla.f32   s2, s18, s0
00003A0C: 85 5a 2d ee vmul.f32   s10, s27, s10
00003A10: 02 6a 0e ee vmla.f32   s12, s28, s4
00003A14: 04 4a 3f ee vadd.f32   s8, s30, s8
00003A18: 02 5a 0a ee vmla.f32   s10, s20, s4
00003A1C: 03 2a 36 ee vadd.f32   s4, s12, s6
00003A20: 01 3a 38 ee vadd.f32   s6, s16, s2
00003A24: 84 1a 24 ee vmul.f32   s2, s9, s8
00003A28: 00 5a 0d ee vmla.f32   s10, s26, s0
00003A2C: 83 1a 05 ee vmla.f32   s2, s11, s6
00003A30: 82 2a 3c ee vadd.f32   s4, s25, s4
00003A34: 85 0a 3a ee vadd.f32   s0, s21, s10
00003A38: 0e 5a 9d ed vldr       s10, [sp, #0x38]
00003A3C: 02 1a 05 ee vmla.f32   s2, s10, s4
00003A40: a8 5a 9f ed vldr       s10, [pc, #0x2a0] ; [0x00003CE8]=9.999999747378752e-05
00003A44: 00 1a 0c ee vmla.f32   s2, s24, s0
00003A48: 45 1a b4 ee vcmp.f32   s2, s10
00003A4C: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003A50: 25 00 00 da ble        #0x3aec
00003A54: 12 5a 9d ed vldr       s10, [sp, #0x48]
00003A58: 10 6a 9d ed vldr       s12, [sp, #0x40]
00003A5C: 04 5a 25 ee vmul.f32   s10, s10, s8
00003A60: 04 4a 26 ee vmul.f32   s8, s12, s8
00003A64: 11 6a 9d ed vldr       s12, [sp, #0x44]
00003A68: 03 5a 06 ee vmla.f32   s10, s12, s6
00003A6C: 0f 6a 9d ed vldr       s12, [sp, #0x3c]
00003A70: 03 4a 06 ee vmla.f32   s8, s12, s6
00003A74: 04 3a 9d ed vldr       s6, [sp, #0x10]
00003A78: 02 5a 03 ee vmla.f32   s10, s6, s4
00003A7C: 03 3a 9d ed vldr       s6, [sp, #0xc]
00003A80: 02 4a 03 ee vmla.f32   s8, s6, s4
00003A84: 14 2a 9d ed vldr       s4, [sp, #0x50]
00003A88: 80 5a 06 ee vmla.f32   s10, s13, s0
00003A8C: 00 4a 02 ee vmla.f32   s8, s4, s0
00003A90: 01 9a c5 ee vdiv.f32   s19, s10, s2
00003A94: 01 ba 84 ee vdiv.f32   s22, s8, s2
00003A98: 90 0a 19 ee vmov       r0, s19
00003A9C: 92 1a 9f ed vldr       s2, [pc, #0x248] ; [0x00003CEC]=1.600000023841858
00003AA0: 10 1a 1b ee vmov       r1, s22
00003AA4: e9 0a b0 ee vabs.f32   s0, s19
00003AA8: 41 0a b4 ee vcmp.f32   s0, s2
00003AAC: 80 00 a0 e1 lsl        r0, r0, #1
00003AB0: ff 04 50 e3 cmp        r0, #0xff000000
00003AB4: 00 00 a0 e3 mov        r0, #0
00003AB8: 81 10 a0 e1 lsl        r1, r1, #1
00003ABC: 01 00 00 33 movwlo     r0, #1
00003AC0: ff 04 51 e3 cmp        r1, #0xff000000
00003AC4: 00 10 a0 e3 mov        r1, #0
00003AC8: 01 10 00 33 movwlo     r1, #1
00003ACC: 10 fa f1 ee vmrs       apsr_nzcv, fpscr
00003AD0: cb 0a b0 4e vabsmi.f32 s0, s22
00003AD4: 41 0a b4 4e vcmpmi.f32 s0, s2
00003AD8: 10 fa f1 4e vmrsmi     apsr_nzcv, fpscr
00003ADC: 02 00 00 5a bpl        #0x3aec
00003AE0: 00 00 51 e3 cmp        r1, #0
00003AE4: 00 00 50 13 cmpne      r0, #0
00003AE8: 1e 00 00 1a bne        #0x3b68
00003AEC: 2c 00 89 e2 add        r0, sb, #0x2c
00003AF0: 9f 1f 90 e1 ldrex      r1, [r0]
00003AF4: 01 10 81 e2 add        r1, r1, #1
00003AF8: 91 2f 80 e1 strex      r2, r1, [r0]
00003AFC: 00 00 52 e3 cmp        r2, #0
00003B00: f9 ff ff 1a bne        #0x3aec
00003B04: 07 ff ff ea b          #0x3728
00003B08: 34 30 89 e5 str        r3, [sb, #0x34]
00003B0C: 3c 02 9f e5 ldr        r0, [pc, #0x23c] ; [0x00003D50]=0x0000B93C
00003B10: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00003B14: 00 00 90 e5 ldr        r0, [r0]
00003B18: 02 00 50 e3 cmp        r0, #2
00003B1C: 33 00 00 9a bls        #0x3bf0
00003B20: 41 00 a0 e3 mov        r0, #0x41
00003B24: 03 10 a0 e3 mov        r1, #3
00003B28: 98 00 8d e5 str        r0, [sp, #0x98]
00003B2C: 18 00 a0 e3 mov        r0, #0x18
00003B30: 88 10 8d e5 str        r1, [sp, #0x88]
00003B34: 0d 10 a0 e3 mov        r1, #0xd
00003B38: 90 00 8d e5 str        r0, [sp, #0x90]
00003B3C: 78 00 8d e5 str        r0, [sp, #0x78]
00003B40: 69 00 a0 e3 mov        r0, #0x69
00003B44: 84 10 8d e5 str        r1, [sp, #0x84]
00003B48: 7c 40 8d e5 str        r4, [sp, #0x7c]
00003B4C: 70 40 8d e5 str        r4, [sp, #0x70]
00003B50: 6c 00 8d e5 str        r0, [sp, #0x6c]
00003B54: 68 30 8d e5 str        r3, [sp, #0x68]
00003B58: f4 01 9f e5 ldr        r0, [pc, #0x1f4] ; [0x00003D54]=0x00005955
00003B5C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000094B9; '[ff14dmg] projection: row-vector[ff14dmg] projection: column-vector'
00003B60: 17 00 00 ea b          #0x3bc4
00003B64: 17 b7 d1 38 ldmlo      r1, {r0, r1, r2, r4, r8, sb, sl, ip, sp, pc} ^
00003B68: 02 00 a0 e3 mov        r0, #2
00003B6C: 34 00 89 e5 str        r0, [sb, #0x34]
00003B70: e0 01 9f e5 ldr        r0, [pc, #0x1e0] ; [0x00003D58]=0x0000B8D8
00003B74: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00003B78: 00 00 90 e5 ldr        r0, [r0]
00003B7C: 03 00 50 e3 cmp        r0, #3
00003B80: 1a 00 00 3a blo        #0x3bf0
00003B84: 47 00 a0 e3 mov        r0, #0x47
00003B88: 03 10 a0 e3 mov        r1, #3
00003B8C: 98 00 8d e5 str        r0, [sp, #0x98]
00003B90: 18 00 a0 e3 mov        r0, #0x18
00003B94: 88 10 8d e5 str        r1, [sp, #0x88]
00003B98: 0d 10 a0 e3 mov        r1, #0xd
00003B9C: 90 00 8d e5 str        r0, [sp, #0x90]
00003BA0: 78 00 8d e5 str        r0, [sp, #0x78]
00003BA4: 6d 00 a0 e3 mov        r0, #0x6d
00003BA8: 84 10 8d e5 str        r1, [sp, #0x84]
00003BAC: 7c 40 8d e5 str        r4, [sp, #0x7c]
00003BB0: 70 40 8d e5 str        r4, [sp, #0x70]
00003BB4: 6c 00 8d e5 str        r0, [sp, #0x6c]
00003BB8: 68 30 8d e5 str        r3, [sp, #0x68]
00003BBC: 98 01 9f e5 ldr        r0, [pc, #0x198] ; [0x00003D5C]=0x00005911
00003BC0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000094D9; '[ff14dmg] projection: column-vector'
00003BC4: 94 00 8d e5 str        r0, [sp, #0x94]
00003BC8: 90 01 9f e5 ldr        r0, [pc, #0x190] ; [0x00003D60]=0x0000582D
00003BCC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009401; 'ff14_damage_text::render'
00003BD0: 8c 00 8d e5 str        r0, [sp, #0x8c]
00003BD4: 88 11 9f e5 ldr        r1, [pc, #0x188] ; [0x00003D64]=0x000044F3
00003BD8: 74 00 8d e5 str        r0, [sp, #0x74]
00003BDC: 65 00 4b e2 sub        r0, fp, #0x65
00003BE0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000080DB; 'src/render.rs'
00003BE4: 80 10 8d e5 str        r1, [sp, #0x80]
00003BE8: 68 10 8d e2 add        r1, sp, #0x68
00003BEC: 00 07 00 eb bl         #0x57f4
00003BF0: 00 2a b6 ee vmov.f32   s4, #5.000000e-01
00003BF4: 0d 1a 9d ed vldr       s2, [sp, #0x34]
00003BF8: 42 0a b0 ee vmov.f32   s0, s4
00003BFC: c2 0a 09 ee vmls.f32   s0, s19, s4
00003C00: 02 2a 0b ee vmla.f32   s4, s22, s4
00003C04: 00 1a 21 ee vmul.f32   s2, s2, s0
00003C08: 0c 0a 9d ed vldr       s0, [sp, #0x30]
00003C0C: 02 0a 60 ee vmul.f32   s1, s0, s4
00003C10: 24 00 89 e2 add        r0, sb, #0x24
00003C14: 9f 1f 90 e1 ldrex      r1, [r0]
00003C18: 01 10 81 e2 add        r1, r1, #1
00003C1C: 91 2f 80 e1 strex      r2, r1, [r0]
00003C20: 00 00 52 e3 cmp        r2, #0
00003C24: f9 ff ff 1a bne        #0x3c10
00003C28: 5c 00 8d e2 add        r0, sp, #0x5c
00003C2C: 0b 0a 9d ed vldr       s0, [sp, #0x2c]
00003C30: 06 10 a0 e1 mov        r1, r6
00003C34: 05 20 a0 e1 mov        r2, r5
00003C38: 0a 30 a0 e1 mov        r3, sl
00003C3C: 00 80 8d e5 str        r8, [sp]
00003C40: 04 40 8d e5 str        r4, [sp, #4]
00003C44: df f4 ff eb bl         #0xfc8
00003C48: 08 4a dd ed vldr       s9, [sp, #0x20]
00003C4C: 01 30 a0 e3 mov        r3, #1
00003C50: 07 5a dd ed vldr       s11, [sp, #0x1c]
00003C54: 06 6a dd ed vldr       s13, [sp, #0x18]
00003C58: 05 7a dd ed vldr       s15, [sp, #0x14]
00003C5C: b1 fe ff ea b          #0x3728
00003C60: 2c 00 89 e2 add        r0, sb, #0x2c
00003C64: 9f 1f 90 e1 ldrex      r1, [r0]
00003C68: 06 10 81 e0 add        r1, r1, r6
00003C6C: 91 2f 80 e1 strex      r2, r1, [r0]
00003C70: 00 00 52 e3 cmp        r2, #0
00003C74: fa ff ff 1a bne        #0x3c64
00003C78: 60 d0 4b e2 sub        sp, fp, #0x60
00003C7C: 10 8b bd ec vpop       {d8, d9, d10, d11, d12, d13, d14, d15}
00003C80: 04 d0 8d e2 add        sp, sp, #4
00003C84: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00003C88: b8 30 9f e5 ldr        r3, [pc, #0xb8] ; [0x00003D48]=0x00009410
00003C8C: 00 00 a0 e3 mov        r0, #0
00003C90: 06 10 a0 e1 mov        r1, r6
00003C94: 40 20 a0 e3 mov        r2, #0x40
00003C98: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000D0B0; relocated pointer -> plugin+0x000080DB
00003C9C: 4c 0a 00 eb bl         #0x65d4
00003CA0: cd cc cc 3f svclo      #0xcccccd
00003CA4: a0 20 9f e5 ldr        r2, [pc, #0xa0] ; [0x00003D4C]=0x000093E8
00003CA8: 06 00 a0 e1 mov        r0, r6
00003CAC: 40 10 a0 e3 mov        r1, #0x40
00003CB0: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D0A0; relocated pointer -> plugin+0x00008018
00003CB4: 6e 0c 00 eb bl         #0x6e74
00003CB8: 1f f0 7f f5 clrex      
00003CBC: 01 00 a0 e3 mov        r0, #1
00003CC0: 01 f0 20 e3 yield      
00003CC4: 9f 1e d9 e1 ldaexb     r1, [sb]
00003CC8: 00 00 51 e3 cmp        r1, #0
00003CCC: 03 00 00 1a bne        #0x3ce0
00003CD0: 90 1f c9 e1 strexb     r1, r0, [sb]
00003CD4: 00 00 51 e3 cmp        r1, #0
00003CD8: 36 fe ff 0a beq        #0x35b8
00003CDC: f7 ff ff ea b          #0x3cc0
00003CE0: 1f f0 7f f5 clrex      
00003CE4: f5 ff ff ea b          #0x3cc0
00003CE8: 17 b7 d1 38 ldmlo      r1, {r0, r1, r2, r4, r8, sb, sl, ip, sp, pc} ^
00003CEC: cd cc cc 3f svclo      #0xcccccd
00003CF0: 28 c2 00 00 andeq      ip, r0, r8, lsr #4
00003CF4: 68 41 01 00 andeq      r4, r1, r8, ror #2
00003CF8: d7 60 00 00 ldrdeq     r6, r7, [r0], -r7
00003CFC: f3 60 00 00 strdeq     r6, r7, [r0], -r3
00003D00: ec c0 00 00 andeq      ip, r0, ip, ror #1
00003D04: cc fc ff ff .byte      0xcc, 0xfc, 0xff, 0xff
00003D08: bc 4e 00 00 strheq     r4, [r0], -ip
00003D0C: 3d 60 00 00 andeq      r6, r0, sp, lsr r0
00003D10: 0f 4d 00 00 andeq      r4, r0, pc, lsl #26
00003D14: 78 c0 00 00 andeq      ip, r0, r8, ror r0
00003D18: 54 c0 00 00 andeq      ip, r0, r4, asr r0
00003D1C: 88 bf 00 00 andeq      fp, r0, r8, lsl #31
00003D20: 3b 5f 00 00 andeq      r5, r0, fp, lsr pc
00003D24: 68 fb ff ff .byte      0x68, 0xfb, 0xff, 0xff
00003D28: 41 4c 00 00 andeq      r4, r0, r1, asr #24
00003D2C: f9 5e 00 00 strdeq     r5, r6, [r0], -sb
00003D30: cb 4b 00 00 andeq      r4, r0, fp, asr #23
00003D34: 2f 5f 00 00 andeq      r5, r0, pc, lsr #30
00003D38: 1c bf 00 00 andeq      fp, r0, ip, lsl pc
00003D3C: 69 61 00 00 andeq      r6, r0, sb, ror #2
00003D40: e0 ca 00 00 andeq      ip, r0, r0, ror #21
00003D44: c8 04 01 00 andeq      r0, r1, r8, asr #9
00003D48: 10 94 00 00 andeq      sb, r0, r0, lsl r4
00003D4C: e8 93 00 00 andeq      sb, r0, r8, ror #7
00003D50: 3c b9 00 00 andeq      fp, r0, ip, lsr sb
00003D54: 55 59 00 00 andeq      r5, r0, r5, asr sb
00003D58: d8 b8 00 00 ldrdeq     fp, ip, [r0], -r8
00003D5C: 11 59 00 00 andeq      r5, r0, r1, lsl sb
00003D60: 2d 58 00 00 andeq      r5, r0, sp, lsr #16
00003D64: f3 44 00 00 strdeq     r4, r5, [r0], -r3
00003D68: 13 61 00 00 andeq      r6, r0, r3, lsl r1

forge_onImGuiInit:
00003D6C: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00003D70: 10 b0 8d e2 add        fp, sp, #0x10
00003D74: 50 d0 4d e2 sub        sp, sp, #0x50
00003D78: 02 40 a0 e1 mov        r4, r2
00003D7C: 01 50 a0 e1 mov        r5, r1
00003D80: 47 0e 00 eb bl         #0x76a4 ; igSetCurrentContext@plt
00003D84: 05 00 a0 e1 mov        r0, r5
00003D88: 04 10 a0 e1 mov        r1, r4
00003D8C: 00 20 a0 e3 mov        r2, #0
00003D90: 00 60 a0 e3 mov        r6, #0
00003D94: 69 0e 00 eb bl         #0x7740 ; igSetAllocatorFunctions@plt
00003D98: 68 04 00 eb bl         #0x4f40
00003D9C: 2c 00 90 e5 ldr        r0, [r0, #0x2c]
00003DA0: 00 20 a0 e3 mov        r2, #0
00003DA4: 04 11 9f e5 ldr        r1, [pc, #0x104] ; [0x00003EB0]=0x00004331
00003DA8: 00 30 a0 e3 mov        r3, #0
00003DAC: 00 60 8d e5 str        r6, [sp]
00003DB0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000080E9; 'app:/nativeNX/ff14dmg/ff14dmg-num.ttf'
00003DB4: 37 0e 00 eb bl         #0x7698 ; ImFontAtlas_AddFontFromFileTTF@plt
00003DB8: 00 40 a0 e1 mov        r4, r0
00003DBC: 5f 04 00 eb bl         #0x4f40
00003DC0: 2c 00 90 e5 ldr        r0, [r0, #0x2c]
00003DC4: 00 20 a0 e3 mov        r2, #0
00003DC8: e4 10 9f e5 ldr        r1, [pc, #0xe4] ; [0x00003EB4]=0x00004333
00003DCC: 00 30 a0 e3 mov        r3, #0
00003DD0: 00 60 8d e5 str        r6, [sp]
00003DD4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000810F; 'app:/nativeNX/ff14dmg/ff14dmg-name.ttf'
00003DD8: 2e 0e 00 eb bl         #0x7698 ; ImFontAtlas_AddFontFromFileTTF@plt
00003DDC: d4 10 9f e5 ldr        r1, [pc, #0xd4] ; [0x00003EB8]=0x000134B4
00003DE0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0001729C; BSS+0x0000729C
00003DE4: 40 40 81 e5 str        r4, [r1, #0x40]
00003DE8: 44 00 81 e5 str        r0, [r1, #0x44]
00003DEC: c8 10 9f e5 ldr        r1, [pc, #0xc8] ; [0x00003EBC]=0x0000B65C
00003DF0: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00003DF4: 00 10 91 e5 ldr        r1, [r1]
00003DF8: 03 00 51 e3 cmp        r1, #3
00003DFC: 29 00 00 3a blo        #0x3ea8
00003E00: 00 00 54 e3 cmp        r4, #0
00003E04: b4 10 9f e5 ldr        r1, [pc, #0xb4] ; [0x00003EC0]=0x000055DD
00003E08: 01 40 00 13 movwne     r4, #1
00003E0C: 00 00 50 e3 cmp        r0, #0
00003E10: 01 00 00 13 movwne     r0, #1
00003E14: a8 20 9f e5 ldr        r2, [pc, #0xa8] ; [0x00003EC4]=0x000042AF
00003E18: a8 30 9f e5 ldr        r3, [pc, #0xa8] ; [0x00003EC8]=0x00004302
00003E1C: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009401; 'ff14_damage_text::render'
00003E20: 06 40 cd e5 strb       r4, [sp, #6]
00003E24: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000080DB; 'src/render.rs'
00003E28: 07 00 cd e5 strb       r0, [sp, #7]
00003E2C: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00008136; ' [ff14dmg] imgui init, fonts num='
00003E30: 94 00 9f e5 ldr        r0, [pc, #0x94] ; [0x00003ECC]=0x0000B61C
00003E34: 07 50 8d e2 add        r5, sp, #7
00003E38: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F45C]=0x00005880; relocated pointer -> plugin+0x00005880
00003E3C: 14 00 8d e5 str        r0, [sp, #0x14]
00003E40: 0c 00 8d e5 str        r0, [sp, #0xc]
00003E44: 06 00 8d e2 add        r0, sp, #6
00003E48: 08 00 8d e5 str        r0, [sp, #8]
00003E4C: 08 00 8d e2 add        r0, sp, #8
00003E50: 48 00 8d e5 str        r0, [sp, #0x48]
00003E54: 18 00 a0 e3 mov        r0, #0x18
00003E58: 40 00 8d e5 str        r0, [sp, #0x40]
00003E5C: 28 00 8d e5 str        r0, [sp, #0x28]
00003E60: 33 00 a0 e3 mov        r0, #0x33
00003E64: 1c 00 8d e5 str        r0, [sp, #0x1c]
00003E68: 01 00 a0 e3 mov        r0, #1
00003E6C: 44 30 8d e5 str        r3, [sp, #0x44]
00003E70: 03 30 a0 e3 mov        r3, #3
00003E74: 18 00 8d e5 str        r0, [sp, #0x18]
00003E78: 11 00 4b e2 sub        r0, fp, #0x11
00003E7C: 3c 10 8d e5 str        r1, [sp, #0x3c]
00003E80: 24 10 8d e5 str        r1, [sp, #0x24]
00003E84: 18 10 8d e2 add        r1, sp, #0x18
00003E88: 38 30 8d e5 str        r3, [sp, #0x38]
00003E8C: 0d 30 a0 e3 mov        r3, #0xd
00003E90: 10 50 8d e5 str        r5, [sp, #0x10]
00003E94: 34 30 8d e5 str        r3, [sp, #0x34]
00003E98: 30 20 8d e5 str        r2, [sp, #0x30]
00003E9C: 2c 60 8d e5 str        r6, [sp, #0x2c]
00003EA0: 20 60 8d e5 str        r6, [sp, #0x20]
00003EA4: 52 06 00 eb bl         #0x57f4
00003EA8: 10 d0 4b e2 sub        sp, fp, #0x10
00003EAC: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00003EB0: 31 43 00 00 andeq      r4, r0, r1, lsr r3
00003EB4: 33 43 00 00 andeq      r4, r0, r3, lsr r3
00003EB8: b4 34 01 00 strheq     r3, [r1], -r4
00003EBC: 5c b6 00 00 andeq      fp, r0, ip, asr r6
00003EC0: dd 55 00 00 ldrdeq     r5, r6, [r0], -sp
00003EC4: af 42 00 00 andeq      r4, r0, pc, lsr #5
00003EC8: 02 43 00 00 andeq      r4, r0, r2, lsl #6
00003ECC: 1c b6 00 00 andeq      fp, r0, ip, lsl r6

forge_onImGuiRender:
00003ED0: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
00003ED4: 18 b0 8d e2 add        fp, sp, #0x18
00003ED8: a8 d0 4d e2 sub        sp, sp, #0xa8
00003EDC: 8c 02 9f e5 ldr        r0, [pc, #0x28c] ; [0x00004170]=0x000042A2
00003EE0: 11 10 a0 e3 mov        r1, #0x11
00003EE4: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000818E; 'FF14 Damage Text'
00003EE8: 04 04 00 eb bl         #0x4f00
00003EEC: 00 00 50 e3 cmp        r0, #0
00003EF0: 9c 00 00 0a beq        #0x4168
00003EF4: 78 82 9f e5 ldr        r8, [pc, #0x278] ; [0x00004174]=0x0000B3E8
00003EF8: 11 10 a0 e3 mov        r1, #0x11
00003EFC: 74 02 9f e5 ldr        r0, [pc, #0x274] ; [0x00004178]=0x00004293
00003F00: 08 80 8f e0 add        r8, pc, r8 ; plugin+0x0000F2F0
00003F04: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000819F; 'Enabled##ff14dmg'
00003F08: 14 20 88 e2 add        r2, r8, #0x14
00003F0C: 20 04 00 eb bl         #0x4f94
00003F10: 64 02 9f e5 ldr        r0, [pc, #0x264] ; [0x0000417C]=0x00004288
00003F14: 00 40 00 e3 movw       r4, #0
00003F18: 08 20 88 e2 add        r2, r8, #8
00003F1C: 00 50 a0 e3 mov        r5, #0
00003F20: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000081B0; 'Size##ff14dmg'
00003F24: 40 40 44 e3 movt       r4, #0x4040 ; constant=0x40400000; f32=3.0
00003F28: 0e 10 a0 e3 mov        r1, #0xe
00003F2C: 3f 34 a0 e3 mov        r3, #0x3f000000
00003F30: f0 40 cd e1 strd       r4, r5, [sp]
00003F34: f5 03 00 eb bl         #0x4f10
00003F38: 40 02 9f e5 ldr        r0, [pc, #0x240] ; [0x00004180]=0x0000426E
00003F3C: cd 3c 0c e3 movw       r3, #0xcccd
00003F40: 0c 20 88 e2 add        r2, r8, #0xc
00003F44: cc 3e 43 e3 movt       r3, #0x3ecc ; constant=0x3ECCCCCD; f32=0.4000000059604645
00003F48: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000081BE; 'Duration (s)##ff14dmg'
00003F4C: 16 10 a0 e3 mov        r1, #0x16
00003F50: f0 40 cd e1 strd       r4, r5, [sp]
00003F54: ed 03 00 eb bl         #0x4f10
00003F58: 24 02 9f e5 ldr        r0, [pc, #0x224] ; [0x00004184]=0x00004264
00003F5C: 00 40 00 e3 movw       r4, #0
00003F60: 10 20 88 e2 add        r2, r8, #0x10
00003F64: 16 43 44 e3 movt       r4, #0x4316 ; constant=0x43160000; f32=150.0
00003F68: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000081D4; 'Rise (px)##ff14dmg'
00003F6C: 13 10 a0 e3 mov        r1, #0x13
00003F70: 00 30 a0 e3 mov        r3, #0
00003F74: f0 40 cd e1 strd       r4, r5, [sp]
00003F78: e4 03 00 eb bl         #0x4f10
00003F7C: 04 02 9f e5 ldr        r0, [pc, #0x204] ; [0x00004188]=0x00004257
00003F80: 15 20 88 e2 add        r2, r8, #0x15
00003F84: 18 10 a0 e3 mov        r1, #0x18
00003F88: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000081E7; 'Diagnostic log##ff14dmg'
00003F8C: 00 04 00 eb bl         #0x4f94
00003F90: f4 91 9f e5 ldr        sb, [pc, #0x1f4] ; [0x0000418C]=0x000132F8
00003F94: 0c 50 8d e2 add        r5, sp, #0xc
00003F98: 00 30 a0 e3 mov        r3, #0
00003F9C: 09 90 8f e0 add        sb, pc, sb ; plugin+0x0001729C; BSS+0x0000729C
00003FA0: 05 20 a0 e1 mov        r2, r5
00003FA4: 0c 10 99 e5 ldr        r1, [sb, #0xc]
00003FA8: e0 01 9f e5 ldr        r0, [pc, #0x1e0] ; [0x00004190]=0x00004243
00003FAC: 0c 10 8d e5 str        r1, [sp, #0xc]
00003FB0: 25 10 a0 e3 mov        r1, #0x25
00003FB4: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000081FF; 'Move names: system language##ff14dmg'
00003FB8: e4 03 00 eb bl         #0x4f50
00003FBC: 00 60 a0 e1 mov        r6, r0
00003FC0: cc 01 9f e5 ldr        r0, [pc, #0x1cc] ; [0x00004194]=0x00004250
00003FC4: 1d 10 a0 e3 mov        r1, #0x1d
00003FC8: 05 20 a0 e1 mov        r2, r5
00003FCC: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00008224; 'Move names: English##ff14dmg'
00003FD0: 01 30 a0 e3 mov        r3, #1
00003FD4: dd 03 00 eb bl         #0x4f50
00003FD8: 00 40 a0 e1 mov        r4, r0
00003FDC: b4 01 9f e5 ldr        r0, [pc, #0x1b4] ; [0x00004198]=0x00004251
00003FE0: 1d 10 a0 e3 mov        r1, #0x1d
00003FE4: 05 20 a0 e1 mov        r2, r5
00003FE8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00008241; 'Move names: Chinese##ff14dmg'
00003FEC: 02 30 a0 e3 mov        r3, #2
00003FF0: 02 70 a0 e3 mov        r7, #2
00003FF4: d5 03 00 eb bl         #0x4f50
00003FF8: 00 00 56 e3 cmp        r6, #0
00003FFC: 02 00 00 1a bne        #0x400c
00004000: 00 00 54 e3 cmp        r4, #0
00004004: 00 00 50 03 cmpeq      r0, #0
00004008: 03 00 00 0a beq        #0x401c
0000400C: 0c 00 9d e5 ldr        r0, [sp, #0xc]
00004010: 02 00 50 e3 cmp        r0, #2
00004014: 00 70 a0 31 movlo      r7, r0
00004018: 0c 70 89 e5 str        r7, [sb, #0xc]
0000401C: 0c 00 99 e5 ldr        r0, [sb, #0xc]
00004020: 1c 10 a0 e3 mov        r1, #0x1c
00004024: 01 00 50 e3 cmp        r0, #1
00004028: 04 00 00 0a beq        #0x4040
0000402C: 02 00 50 e3 cmp        r0, #2
00004030: 05 00 00 1a bne        #0x404c
00004034: 68 01 9f e5 ldr        r0, [pc, #0x168] ; [0x000041A4]=0x000051E5
00004038: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009225; 'Move names: Chinese (forced)Move names: language unreadable, using EnglishMove names: Chinese (conso'
0000403C: 1a 00 00 ea b          #0x40ac
00004040: 54 01 9f e5 ldr        r0, [pc, #0x154] ; [0x0000419C]=0x000051BD
00004044: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009209; 'Move names: English (forced)Move names: Chinese (forced)Move names: language unreadable, using Engli'
00004048: 17 00 00 ea b          #0x40ac
0000404C: 08 20 99 e5 ldr        r2, [sb, #8]
00004050: 26 10 a0 e3 mov        r1, #0x26
00004054: 10 00 99 e5 ldr        r0, [sb, #0x10]
00004058: 00 00 52 e3 cmp        r2, #0
0000405C: 04 00 00 0a beq        #0x4074
00004060: 01 00 52 e3 cmp        r2, #1
00004064: 04 00 00 1a bne        #0x407c
00004068: 30 01 9f e5 ldr        r0, [pc, #0x130] ; [0x000041A0]=0x000051FB
0000406C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000926F; 'Move names: Chinese (console language)Move names: Chinese (game language)Move names: English (consol'
00004070: 0d 00 00 ea b          #0x40ac
00004074: 00 00 50 e3 cmp        r0, #0
00004078: 08 00 00 0a beq        #0x40a0
0000407C: 01 00 50 e3 cmp        r0, #1
00004080: 03 00 00 1a bne        #0x4094
00004084: 20 01 9f e5 ldr        r0, [pc, #0x120] ; [0x000041AC]=0x00005201
00004088: 23 10 a0 e3 mov        r1, #0x23
0000408C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009295; 'Move names: Chinese (game language)Move names: English (console language)?'
00004090: 05 00 00 ea b          #0x40ac
00004094: 14 01 9f e5 ldr        r0, [pc, #0x114] ; [0x000041B0]=0x00005218
00004098: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000092B8; 'Move names: English (console language)?'
0000409C: 02 00 00 ea b          #0x40ac
000040A0: 00 01 9f e5 ldr        r0, [pc, #0x100] ; [0x000041A8]=0x00005191
000040A4: 2e 10 a0 e3 mov        r1, #0x2e
000040A8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009241; 'Move names: language unreadable, using EnglishMove names: Chinese (console language)Move names: Chin'
000040AC: ad 03 00 eb bl         #0x4f68
000040B0: fc 00 9f e5 ldr        r0, [pc, #0xfc] ; [0x000041B4]=0x00004196
000040B4: 1a 10 a0 e3 mov        r1, #0x1a
000040B8: 00 20 a0 e3 mov        r2, #0
000040BC: 00 30 a0 e3 mov        r3, #0
000040C0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000825E; 'Show test number##ff14dmg'
000040C4: ac 03 00 eb bl         #0x4f7c
000040C8: 00 00 50 e3 cmp        r0, #0
000040CC: 04 00 98 15 ldrne      r0, [r8, #4]
000040D0: 3c 00 89 15 strne      r0, [sb, #0x3c]
000040D4: 34 00 99 e5 ldr        r0, [sb, #0x34]
000040D8: 01 00 50 e3 cmp        r0, #1
000040DC: 05 00 00 0a beq        #0x40f8
000040E0: 02 00 50 e3 cmp        r0, #2
000040E4: 07 00 00 1a bne        #0x4108
000040E8: d0 00 9f e5 ldr        r0, [pc, #0xd0] ; [0x000041C0]=0x00005371
000040EC: 19 10 a0 e3 mov        r1, #0x19
000040F0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009469; 'projection: column-vectorprojection: not yet determinedcamera: nonecamera: main![ff14dmg] projection'
000040F4: 06 00 00 ea b          #0x4114
000040F8: bc 00 9f e5 ldr        r0, [pc, #0xbc] ; [0x000041BC]=0x0000534B
000040FC: 16 10 a0 e3 mov        r1, #0x16
00004100: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009453; 'projection: row-vectorprojection: column-vectorprojection: not yet determinedcamera: nonecamera: mai'
00004104: 02 00 00 ea b          #0x4114
00004108: a8 00 9f e5 ldr        r0, [pc, #0xa8] ; [0x000041B8]=0x0000536A
0000410C: 1e 10 a0 e3 mov        r1, #0x1e
00004110: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009482; 'projection: not yet determinedcamera: nonecamera: main![ff14dmg] projection: row-vector[ff14dmg] pro'
00004114: 93 03 00 eb bl         #0x4f68
00004118: 10 00 8d e2 add        r0, sp, #0x10
0000411C: d2 f2 ff eb bl         #0xc6c
00004120: 9c 10 9f e5 ldr        r1, [pc, #0x9c] ; [0x000041C4]=0x00005378
00004124: a4 30 9d e5 ldr        r3, [sp, #0xa4]
00004128: 10 20 9d e5 ldr        r2, [sp, #0x10]
0000412C: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000094AC; 'camera: main![ff14dmg] projection: row-vector[ff14dmg] projection: column-vector'
00004130: 90 70 9f e5 ldr        r7, [pc, #0x90] ; [0x000041C8]=0x00005358
00004134: 00 00 53 e3 cmp        r3, #0
00004138: 8c 00 9f e5 ldr        r0, [pc, #0x8c] ; [0x000041CC]=0x00004F25
0000413C: 0c 30 a0 e3 mov        r3, #0xc
00004140: 07 70 8f e0 add        r7, pc, r7 ; plugin+0x000094A0; 'camera: nonecamera: main![ff14dmg] projection: row-vector[ff14dmg] projection: column-vector'
00004144: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009071; 'camera: fallbackFinishing ThrustSpirit ReckoningSpirit Blade IIICharged Slash IIValor Charge IIIBack'
00004148: 01 00 a0 01 moveq      r0, r1
0000414C: 0c 10 a0 e3 mov        r1, #0xc
00004150: 10 10 00 13 movwne     r1, #0x10
00004154: 00 00 52 e3 cmp        r2, #0
00004158: 07 00 a0 01 moveq      r0, r7
0000415C: 03 10 a0 01 moveq      r1, r3
00004160: 80 03 00 eb bl         #0x4f68
00004164: 61 03 00 eb bl         #0x4ef0
00004168: 18 d0 4b e2 sub        sp, fp, #0x18
0000416C: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
00004170: a2 42 00 00 andeq      r4, r0, r2, lsr #5
00004174: e8 b3 00 00 andeq      fp, r0, r8, ror #7
00004178: 93 42 00 00 muleq      r0, r3, r2
0000417C: 88 42 00 00 andeq      r4, r0, r8, lsl #5
00004180: 6e 42 00 00 andeq      r4, r0, lr, ror #4
00004184: 64 42 00 00 andeq      r4, r0, r4, ror #4
00004188: 57 42 00 00 andeq      r4, r0, r7, asr r2
0000418C: f8 32 01 00 strdeq     r3, r4, [r1], -r8
00004190: 43 42 00 00 andeq      r4, r0, r3, asr #4
00004194: 50 42 00 00 andeq      r4, r0, r0, asr r2
00004198: 51 42 00 00 andeq      r4, r0, r1, asr r2
0000419C: bd 51 00 00 strheq     r5, [r0], -sp
000041A0: fb 51 00 00 strdeq     r5, r6, [r0], -fp
000041A4: e5 51 00 00 andeq      r5, r0, r5, ror #3
000041A8: 91 51 00 00 muleq      r0, r1, r1
000041AC: 01 52 00 00 andeq      r5, r0, r1, lsl #4
000041B0: 18 52 00 00 andeq      r5, r0, r8, lsl r2
000041B4: 96 41 00 00 muleq      r0, r6, r1
000041B8: 6a 53 00 00 andeq      r5, r0, sl, ror #6
000041BC: 4b 53 00 00 andeq      r5, r0, fp, asr #6
000041C0: 71 53 00 00 andeq      r5, r0, r1, ror r3
000041C4: 78 53 00 00 andeq      r5, r0, r8, ror r3
000041C8: 58 53 00 00 andeq      r5, r0, r8, asr r3
000041CC: 25 4f 00 00 andeq      r4, r0, r5, lsr #30

forge_onInit:
000041D0: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
000041D4: 1c b0 8d e2 add        fp, sp, #0x1c
000041D8: 64 d0 4d e2 sub        sp, sp, #0x64
000041DC: 33 03 00 eb bl         #0x4eb0
000041E0: 00 00 50 e3 cmp        r0, #0
000041E4: 97 01 00 1a bne        #0x4848
000041E8: d7 01 00 eb bl         #0x494c
000041EC: 7c 66 9f e5 ldr        r6, [pc, #0x67c] ; [0x00004870]=0x00013098
000041F0: 68 19 00 e3 movw       r1, #0x968
000041F4: 78 26 9f e5 ldr        r2, [pc, #0x678] ; [0x00004874]=0xFFFFCC90
000041F8: 17 10 40 e3 movt       r1, #0x17 ; constant=0x00170968
000041FC: 06 60 8f e0 add        r6, pc, r6 ; plugin+0x0001729C; BSS+0x0000729C
00004200: 04 00 8d e5 str        r0, [sp, #4]
00004204: 01 10 80 e0 add        r1, r0, r1
00004208: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00000EA0
0000420C: 30 30 86 e2 add        r3, r6, #0x30
00004210: 08 00 8d e2 add        r0, sp, #8
00004214: 46 0d 00 eb bl         #0x7734 ; forge_hook_create@plt
00004218: 04 00 9d e5 ldr        r0, [sp, #4]
0000421C: 04 30 86 e2 add        r3, r6, #4
00004220: 50 26 9f e5 ldr        r2, [pc, #0x650] ; [0x00004878]=0xFFFFBFA0
00004224: 66 0e 80 e2 add        r0, r0, #0x660
00004228: 5e 19 80 e2 add        r1, r0, #0x178000
0000422C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000001D4
00004230: 08 00 8d e2 add        r0, sp, #8
00004234: 3e 0d 00 eb bl         #0x7734 ; forge_hook_create@plt
00004238: f8 16 0d e3 movw       r1, #0xd6f8
0000423C: 04 00 9d e5 ldr        r0, [sp, #4]
00004240: 34 26 9f e5 ldr        r2, [pc, #0x634] ; [0x0000487C]=0xFFFFDE14
00004244: 09 10 40 e3 movt       r1, #9 ; constant=0x0009D6F8
00004248: 01 10 80 e0 add        r1, r0, r1
0000424C: 50 30 86 e2 add        r3, r6, #0x50
00004250: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000206C
00004254: 08 00 8d e2 add        r0, sp, #8
00004258: 35 0d 00 eb bl         #0x7734 ; forge_hook_create@plt
0000425C: 9c 10 09 e3 movw       r1, #0x909c
00004260: 04 00 9d e5 ldr        r0, [sp, #4]
00004264: 14 26 9f e5 ldr        r2, [pc, #0x614] ; [0x00004880]=0xFFFFDAE0
00004268: b8 10 40 e3 movt       r1, #0xb8 ; constant=0x00B8909C
0000426C: 01 10 80 e0 add        r1, r0, r1
00004270: 48 30 86 e2 add        r3, r6, #0x48
00004274: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00001D5C
00004278: 08 00 8d e2 add        r0, sp, #8
0000427C: 2c 0d 00 eb bl         #0x7734 ; forge_hook_create@plt
00004280: 44 18 05 e3 movw       r1, #0x5844
00004284: 04 00 9d e5 ldr        r0, [sp, #4]
00004288: f4 25 9f e5 ldr        r2, [pc, #0x5f4] ; [0x00004884]=0xFFFFDB20
0000428C: 88 10 40 e3 movt       r1, #0x88 ; constant=0x00885844
00004290: 08 a0 8d e2 add        sl, sp, #8
00004294: 01 10 80 e0 add        r1, r0, r1
00004298: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00001DC0
0000429C: 4c 30 86 e2 add        r3, r6, #0x4c
000042A0: 0a 00 a0 e1 mov        r0, sl
000042A4: 22 0d 00 eb bl         #0x7734 ; forge_hook_create@plt
000042A8: d8 95 9f e5 ldr        sb, [pc, #0x5d8] ; [0x00004888]=0x0000B1A0
000042AC: 09 90 9f e7 ldr        sb, [pc, sb] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
000042B0: 00 00 99 e5 ldr        r0, [sb]
000042B4: 03 00 50 e3 cmp        r0, #3
000042B8: 21 00 00 3a blo        #0x4344
000042BC: c8 05 9f e5 ldr        r0, [pc, #0x5c8] ; [0x0000488C]=0x00004D71
000042C0: c8 15 9f e5 ldr        r1, [pc, #0x5c8] ; [0x00004890]=0x00003D35
000042C4: c8 25 9f e5 ldr        r2, [pc, #0x5c8] ; [0x00004894]=0x00004D2D
000042C8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009041; 'ff14_damage_text0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpir'
000042CC: c4 35 9f e5 ldr        r3, [pc, #0x5c4] ; [0x00004898]=0x0000B178
000042D0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000800D; 'src/lib.rs'
000042D4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009009; '/[ff14dmg] loaded, hooks installed at text base '
000042D8: 03 30 9f e7 ldr        r3, [pc, r3] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
000042DC: 2c 30 0b e5 str        r3, [fp, #-0x2c]
000042E0: 04 30 8d e2 add        r3, sp, #4
000042E4: 2c 00 8d e5 str        r0, [sp, #0x2c]
000042E8: 14 00 8d e5 str        r0, [sp, #0x14]
000042EC: c8 00 a0 e3 mov        r0, #0xc8
000042F0: 30 30 0b e5 str        r3, [fp, #-0x30]
000042F4: 30 30 4b e2 sub        r3, fp, #0x30
000042F8: 20 10 8d e5 str        r1, [sp, #0x20]
000042FC: 00 10 a0 e3 mov        r1, #0
00004300: 0c 00 8d e5 str        r0, [sp, #0xc]
00004304: 01 00 a0 e3 mov        r0, #1
00004308: 38 30 8d e5 str        r3, [sp, #0x38]
0000430C: 03 30 a0 e3 mov        r3, #3
00004310: 08 00 8d e5 str        r0, [sp, #8]
00004314: 1d 00 4b e2 sub        r0, fp, #0x1d
00004318: 1c 10 8d e5 str        r1, [sp, #0x1c]
0000431C: 10 10 8d e5 str        r1, [sp, #0x10]
00004320: 08 10 8d e2 add        r1, sp, #8
00004324: 34 20 8d e5 str        r2, [sp, #0x34]
00004328: 10 20 a0 e3 mov        r2, #0x10
0000432C: 28 30 8d e5 str        r3, [sp, #0x28]
00004330: 0a 30 a0 e3 mov        r3, #0xa
00004334: 30 20 8d e5 str        r2, [sp, #0x30]
00004338: 24 30 8d e5 str        r3, [sp, #0x24]
0000433C: 18 20 8d e5 str        r2, [sp, #0x18]
00004340: 2b 05 00 eb bl         #0x57f4
00004344: 80 01 00 eb bl         #0x494c
00004348: 2c 12 08 e3 movw       r1, #0x822c
0000434C: 83 11 40 e3 movt       r1, #0x183 ; constant=0x0183822C
00004350: 01 10 90 e7 ldr        r1, [r0, r1]
00004354: 01 08 51 e3 cmp        r1, #0x10000
00004358: 07 00 00 3a blo        #0x437c
0000435C: 01 70 c1 e3 bic        r7, r1, #1
00004360: 00 00 57 e1 cmp        r7, r0
00004364: 2c 00 00 3a blo        #0x441c
00004368: 78 2d 0a e3 movw       r2, #0xad78
0000436C: 84 21 40 e3 movt       r2, #0x184 ; constant=0x0184AD78
00004370: 02 20 80 e0 add        r2, r0, r2
00004374: 02 00 57 e1 cmp        r7, r2
00004378: 27 00 00 2a bhs        #0x441c
0000437C: 00 20 99 e5 ldr        r2, [sb]
00004380: 02 00 52 e3 cmp        r2, #2
00004384: fe 00 00 9a bls        #0x4784
00004388: 0c 25 9f e5 ldr        r2, [pc, #0x50c] ; [0x0000489C]=0x00004DD3
0000438C: 00 00 41 e0 sub        r0, r1, r0
00004390: 08 35 9f e5 ldr        r3, [pc, #0x508] ; [0x000048A0]=0x00003CAA
00004394: 03 10 a0 e3 mov        r1, #3
00004398: 04 75 9f e5 ldr        r7, [pc, #0x504] ; [0x000048A4]=0x00003CAE
0000439C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009177; 'ff14_damage_text::lang[ff14dmg] language: console language call failed'
000043A0: 38 00 0b e5 str        r0, [fp, #-0x38]
000043A4: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00008056; 'src/lang.rs'
000043A8: f8 04 9f e5 ldr        r0, [pc, #0x4f8] ; [0x000048A8]=0x0000B0A0
000043AC: 07 70 8f e0 add        r7, pc, r7 ; plugin+0x00008062; '$[ff14dmg] language: GOT slot = main+'
000043B0: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
000043B4: 2c 00 0b e5 str        r0, [fp, #-0x2c]
000043B8: 38 00 4b e2 sub        r0, fp, #0x38
000043BC: 30 00 0b e5 str        r0, [fp, #-0x30]
000043C0: 30 00 4b e2 sub        r0, fp, #0x30
000043C4: 28 10 8d e5 str        r1, [sp, #0x28]
000043C8: 0b 10 a0 e3 mov        r1, #0xb
000043CC: 38 00 8d e5 str        r0, [sp, #0x38]
000043D0: 16 00 a0 e3 mov        r0, #0x16
000043D4: 24 10 8d e5 str        r1, [sp, #0x24]
000043D8: 00 10 a0 e3 mov        r1, #0
000043DC: 34 70 8d e5 str        r7, [sp, #0x34]
000043E0: 30 00 8d e5 str        r0, [sp, #0x30]
000043E4: 18 00 8d e5 str        r0, [sp, #0x18]
000043E8: 60 00 a0 e3 mov        r0, #0x60
000043EC: 2c 20 8d e5 str        r2, [sp, #0x2c]
000043F0: 20 30 8d e5 str        r3, [sp, #0x20]
000043F4: 1c 10 8d e5 str        r1, [sp, #0x1c]
000043F8: 14 20 8d e5 str        r2, [sp, #0x14]
000043FC: 10 10 8d e5 str        r1, [sp, #0x10]
00004400: 0c 00 8d e5 str        r0, [sp, #0xc]
00004404: 01 00 a0 e3 mov        r0, #1
00004408: 08 00 8d e5 str        r0, [sp, #8]
0000440C: 1d 00 4b e2 sub        r0, fp, #0x1d
00004410: 08 10 8d e2 add        r1, sp, #8
00004414: f6 04 00 eb bl         #0x57f4
00004418: d9 00 00 ea b          #0x4784
0000441C: 00 80 a0 e1 mov        r8, r0
00004420: 50 00 c0 f2 vmov.i32   q8, #0
00004424: 01 00 a0 e3 mov        r0, #1
00004428: 0a 50 a0 e1 mov        r5, sl
0000442C: c0 0a 45 f4 vst1.64    {d16, d17}, [r5], r0
00004430: 0a 00 a0 e1 mov        r0, sl
00004434: 31 ff 2f e1 blx        r1
00004438: 00 00 d5 e5 ldrb       r0, [r5]
0000443C: 00 30 a0 e3 mov        r3, #0
00004440: 08 20 dd e5 ldrb       r2, [sp, #8]
00004444: 61 10 40 e2 sub        r1, r0, #0x61
00004448: 61 50 42 e2 sub        r5, r2, #0x61
0000444C: 01 20 42 e2 sub        r2, r2, #1
00004450: 71 10 ef e6 uxtb       r1, r1
00004454: 1a 00 51 e3 cmp        r1, #0x1a
00004458: 00 10 a0 e3 mov        r1, #0
0000445C: 01 10 00 33 movwlo     r1, #1
00004460: 1a 00 55 e3 cmp        r5, #0x1a
00004464: 01 30 00 33 movwlo     r3, #1
00004468: 01 10 03 e0 and        r1, r3, r1
0000446C: 1e 00 52 e3 cmp        r2, #0x1e
00004470: 0c 00 00 8a bhi        #0x44a8
00004474: 0e 50 dd e5 ldrb       r5, [sp, #0xe]
00004478: 0a 20 9d e5 ldr        r2, [sp, #0xa]
0000447C: 00 00 85 e1 orr        r0, r5, r0
00004480: 0f 30 dd e5 ldrb       r3, [sp, #0xf]
00004484: 70 00 ef e6 uxtb       r0, r0
00004488: 00 00 82 e1 orr        r0, r2, r0
0000448C: 03 00 80 e1 orr        r0, r0, r3
00004490: 10 0f 6f e1 clz        r0, r0
00004494: a0 02 a0 e1 lsr        r0, r0, #5
00004498: 01 00 80 e1 orr        r0, r0, r1
0000449C: 01 00 10 e3 tst        r0, #1
000044A0: 02 00 00 1a bne        #0x44b0
000044A4: 1b 00 00 ea b          #0x4518
000044A8: 00 00 51 e3 cmp        r1, #0
000044AC: 19 00 00 0a beq        #0x4518
000044B0: f4 03 9f e5 ldr        r0, [pc, #0x3f4] ; [0x000048AC]=0x00004C9A
000044B4: 30 20 4b e2 sub        r2, fp, #0x30
000044B8: cf 0a 6a f4 vld1.64    {d16, d17}, [sl]
000044BC: 01 50 a0 e3 mov        r5, #1
000044C0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009162; 'game desired languageff14_damage_text::lang[ff14dmg] language: console language call failed'
000044C4: 02 40 a0 e1 mov        r4, r2
000044C8: 15 10 a0 e3 mov        r1, #0x15
000044CC: c5 0a 44 f4 vst1.64    {d16, d17}, [r4], r5
000044D0: 6f ef ff eb bl         #0x294
000044D4: 30 00 5b e5 ldrb       r0, [fp, #-0x30]
000044D8: 00 10 d4 e5 ldrb       r1, [r4]
000044DC: 7a 00 50 e3 cmp        r0, #0x7a
000044E0: 68 00 51 03 cmpeq      r1, #0x68
000044E4: 0a 00 00 0a beq        #0x4514
000044E8: 2e 20 5b e5 ldrb       r2, [fp, #-0x2e]
000044EC: 01 04 80 e1 orr        r0, r0, r1, lsl #8
000044F0: 2d 30 5b e5 ldrb       r3, [fp, #-0x2d]
000044F4: 02 50 a0 e3 mov        r5, #2
000044F8: 02 08 80 e1 orr        r0, r0, r2, lsl #16
000044FC: 03 0c 80 e1 orr        r0, r0, r3, lsl #24
00004500: 06 00 40 e2 sub        r0, r0, #6
00004504: 0a 00 50 e3 cmp        r0, #0xa
00004508: a0 13 9f 95 ldrls      r1, [pc, #0x3a0] ; [0x000048B0]=0x00005B9C
0000450C: 01 10 8f 90 addls      r1, pc, r1 ; plugin+0x0000A0B0
00004510: 00 50 d1 97 ldrbls     r5, [r1, r0]
00004514: 10 50 86 e5 str        r5, [r6, #0x10]
00004518: a9 00 07 e3 movw       r0, #0x70a9
0000451C: 17 00 40 e3 movt       r0, #0x17 ; constant=0x001770A9
00004520: 00 00 57 e1 cmp        r7, r0
00004524: 96 00 00 3a blo        #0x4784
00004528: 58 0f 08 e3 movw       r0, #0x8f58
0000452C: e8 0f 4f e3 movt       r0, #0xffe8 ; constant=0xFFE88F58
00004530: 00 10 87 e0 add        r1, r7, r0
00004534: fe 0f 00 e3 movw       r0, #0xffe
00004538: 00 00 11 e1 tst        r1, r0
0000453C: 53 00 00 1a bne        #0x4690
00004540: 08 00 91 e5 ldr        r0, [r1, #8]
00004544: 4d 2f 04 e3 movw       r2, #0x4f4d
00004548: 44 20 43 e3 movt       r2, #0x3044 ; constant=0x30444F4D
0000454C: 02 00 50 e1 cmp        r0, r2
00004550: 4e 00 00 1a bne        #0x4690
00004554: 00 00 99 e5 ldr        r0, [sb]
00004558: 03 00 50 e3 cmp        r0, #3
0000455C: 15 00 00 3a blo        #0x45b8
00004560: 4c 23 9f e5 ldr        r2, [pc, #0x34c] ; [0x000048B4]=0x00004BFF
00004564: 08 10 41 e0 sub        r1, r1, r8
00004568: 48 03 9f e5 ldr        r0, [pc, #0x348] ; [0x000048B8]=0x00003AA5
0000456C: 48 33 9f e5 ldr        r3, [pc, #0x348] ; [0x000048BC]=0x00008AC8
00004570: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009177; 'ff14_damage_text::lang[ff14dmg] language: console language call failed'
00004574: 38 10 0b e5 str        r1, [fp, #-0x38]
00004578: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00008025; '.[ff14dmg] language: SDK module loaded at main+'
0000457C: 3c 13 9f e5 ldr        r1, [pc, #0x33c] ; [0x000048C0]=0x0000AECC
00004580: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000D050; relocated pointer -> plugin+0x00008056
00004584: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
00004588: 2c 10 0b e5 str        r1, [fp, #-0x2c]
0000458C: 38 10 4b e2 sub        r1, fp, #0x38
00004590: 30 10 0b e5 str        r1, [fp, #-0x30]
00004594: 16 10 a0 e3 mov        r1, #0x16
00004598: 14 10 8d e5 str        r1, [sp, #0x14]
0000459C: 0c 10 8d e5 str        r1, [sp, #0xc]
000045A0: 30 10 4b e2 sub        r1, fp, #0x30
000045A4: 10 20 8d e5 str        r2, [sp, #0x10]
000045A8: 08 20 8d e5 str        r2, [sp, #8]
000045AC: 08 20 8d e2 add        r2, sp, #8
000045B0: 18 30 8d e5 str        r3, [sp, #0x18]
000045B4: e8 ee ff eb bl         #0x15c
000045B8: 50 00 c0 f2 vmov.i32   q8, #0
000045BC: 01 00 a0 e3 mov        r0, #1
000045C0: 0a 40 a0 e1 mov        r4, sl
000045C4: c0 0a 44 f4 vst1.64    {d16, d17}, [r4], r0
000045C8: 7a 0f 87 e2 add        r0, r7, #0x1e8
000045CC: 46 1b 80 e2 add        r1, r0, #0x11800
000045D0: 0a 00 a0 e1 mov        r0, sl
000045D4: 31 ff 2f e1 blx        r1
000045D8: 00 00 d4 e5 ldrb       r0, [r4]
000045DC: 00 30 a0 e3 mov        r3, #0
000045E0: 08 20 dd e5 ldrb       r2, [sp, #8]
000045E4: 61 10 40 e2 sub        r1, r0, #0x61
000045E8: 61 70 42 e2 sub        r7, r2, #0x61
000045EC: 01 20 42 e2 sub        r2, r2, #1
000045F0: 71 10 ef e6 uxtb       r1, r1
000045F4: 1a 00 51 e3 cmp        r1, #0x1a
000045F8: 00 10 a0 e3 mov        r1, #0
000045FC: 01 10 00 33 movwlo     r1, #1
00004600: 1a 00 57 e3 cmp        r7, #0x1a
00004604: 01 30 00 33 movwlo     r3, #1
00004608: 01 10 03 e0 and        r1, r3, r1
0000460C: 1e 00 52 e3 cmp        r2, #0x1e
00004610: 3f 00 00 8a bhi        #0x4714
00004614: 0e 70 dd e5 ldrb       r7, [sp, #0xe]
00004618: 0a 20 9d e5 ldr        r2, [sp, #0xa]
0000461C: 00 00 87 e1 orr        r0, r7, r0
00004620: 0f 30 dd e5 ldrb       r3, [sp, #0xf]
00004624: 70 00 ef e6 uxtb       r0, r0
00004628: 00 00 82 e1 orr        r0, r2, r0
0000462C: 03 00 80 e1 orr        r0, r0, r3
00004630: 10 0f 6f e1 clz        r0, r0
00004634: a0 02 a0 e1 lsr        r0, r0, #5
00004638: 01 00 80 e1 orr        r0, r0, r1
0000463C: 01 00 10 e3 tst        r0, #1
00004640: 35 00 00 1a bne        #0x471c
00004644: 00 00 99 e5 ldr        r0, [sb]
00004648: 03 00 50 e3 cmp        r0, #3
0000464C: 4c 00 00 3a blo        #0x4784
00004650: 6c 12 9f e5 ldr        r1, [pc, #0x26c] ; [0x000048C4]=0x00004B0F
00004654: 16 30 a0 e3 mov        r3, #0x16
00004658: 68 02 9f e5 ldr        r0, [pc, #0x268] ; [0x000048C8]=0x00004B21
0000465C: 68 22 9f e5 ldr        r2, [pc, #0x268] ; [0x000048CC]=0x000089EC
00004660: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009177; 'ff14_damage_text::lang[ff14dmg] language: console language call failed'
00004664: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000918D; '[ff14dmg] language: console language call failed'
00004668: 10 10 8d e5 str        r1, [sp, #0x10]
0000466C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000D060; relocated pointer -> plugin+0x00008056
00004670: 18 20 8d e5 str        r2, [sp, #0x18]
00004674: 08 20 8d e2 add        r2, sp, #8
00004678: 08 10 8d e5 str        r1, [sp, #8]
0000467C: 61 10 a0 e3 mov        r1, #0x61
00004680: 14 30 8d e5 str        r3, [sp, #0x14]
00004684: 0c 30 8d e5 str        r3, [sp, #0xc]
00004688: b3 ee ff eb bl         #0x15c
0000468C: 3c 00 00 ea b          #0x4784
00004690: 00 00 99 e5 ldr        r0, [sb]
00004694: 03 00 50 e3 cmp        r0, #3
00004698: 39 00 00 3a blo        #0x4784
0000469C: 34 02 9f e5 ldr        r0, [pc, #0x234] ; [0x000048D8]=0x00004B0C
000046A0: 08 10 41 e0 sub        r1, r1, r8
000046A4: 30 22 9f e5 ldr        r2, [pc, #0x230] ; [0x000048DC]=0x00004AB7
000046A8: 38 60 4b e2 sub        r6, fp, #0x38
000046AC: 2c 32 9f e5 ldr        r3, [pc, #0x22c] ; [0x000048E0]=0x0000398E
000046B0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000091C4; '2[ff14dmg] language: SDK base check failed (slot - '
000046B4: 28 72 9f e5 ldr        r7, [pc, #0x228] ; [0x000048E4]=0x00004AF0
000046B8: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009177; 'ff14_damage_text::lang[ff14dmg] language: console language call failed'
000046BC: 38 10 0b e5 str        r1, [fp, #-0x38]
000046C0: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00008056; 'src/lang.rs'
000046C4: 1c 12 9f e5 ldr        r1, [pc, #0x21c] ; [0x000048E8]=0x0000AD84
000046C8: 07 70 8f e0 add        r7, pc, r7 ; plugin+0x000091C0
000046CC: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
000046D0: 24 10 0b e5 str        r1, [fp, #-0x24]
000046D4: 2c 10 0b e5 str        r1, [fp, #-0x2c]
000046D8: 30 10 4b e2 sub        r1, fp, #0x30
000046DC: 38 10 8d e5 str        r1, [sp, #0x38]
000046E0: 03 10 a0 e3 mov        r1, #3
000046E4: 34 00 8d e5 str        r0, [sp, #0x34]
000046E8: 16 00 a0 e3 mov        r0, #0x16
000046EC: 28 10 8d e5 str        r1, [sp, #0x28]
000046F0: 0b 10 a0 e3 mov        r1, #0xb
000046F4: 24 10 8d e5 str        r1, [sp, #0x24]
000046F8: 00 10 a0 e3 mov        r1, #0
000046FC: 30 00 8d e5 str        r0, [sp, #0x30]
00004700: 18 00 8d e5 str        r0, [sp, #0x18]
00004704: 71 00 a0 e3 mov        r0, #0x71
00004708: 28 60 0b e5 str        r6, [fp, #-0x28]
0000470C: 30 70 0b e5 str        r7, [fp, #-0x30]
00004710: 35 ff ff ea b          #0x43ec
00004714: 00 00 51 e3 cmp        r1, #0
00004718: c9 ff ff 0a beq        #0x4644
0000471C: ac 01 9f e5 ldr        r0, [pc, #0x1ac] ; [0x000048D0]=0x0000492D
00004720: 30 20 4b e2 sub        r2, fp, #0x30
00004724: cf 0a 6a f4 vld1.64    {d16, d17}, [sl]
00004728: 01 40 a0 e3 mov        r4, #1
0000472C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00009061; 'console languagecamera: fallbackFinishing ThrustSpirit ReckoningSpirit Blade IIICharged Slash IIValo'
00004730: 02 50 a0 e1 mov        r5, r2
00004734: 10 10 a0 e3 mov        r1, #0x10
00004738: c4 0a 45 f4 vst1.64    {d16, d17}, [r5], r4
0000473C: d4 ee ff eb bl         #0x294
00004740: 30 00 5b e5 ldrb       r0, [fp, #-0x30]
00004744: 00 10 d5 e5 ldrb       r1, [r5]
00004748: 7a 00 50 e3 cmp        r0, #0x7a
0000474C: 68 00 51 03 cmpeq      r1, #0x68
00004750: 0a 00 00 0a beq        #0x4780
00004754: 2e 20 5b e5 ldrb       r2, [fp, #-0x2e]
00004758: 01 04 80 e1 orr        r0, r0, r1, lsl #8
0000475C: 2d 30 5b e5 ldrb       r3, [fp, #-0x2d]
00004760: 02 40 a0 e3 mov        r4, #2
00004764: 02 08 80 e1 orr        r0, r0, r2, lsl #16
00004768: 03 0c 80 e1 orr        r0, r0, r3, lsl #24
0000476C: 06 00 40 e2 sub        r0, r0, #6
00004770: 0a 00 50 e3 cmp        r0, #0xa
00004774: 58 11 9f 95 ldrls      r1, [pc, #0x158] ; [0x000048D4]=0x00005930
00004778: 01 10 8f 90 addls      r1, pc, r1 ; plugin+0x0000A0B0
0000477C: 00 40 d1 97 ldrbls     r4, [r1, r0]
00004780: 08 40 86 e5 str        r4, [r6, #8]
00004784: 6c 00 00 eb bl         #0x493c
00004788: 38 00 0b e5 str        r0, [fp, #-0x38]
0000478C: 00 10 99 e5 ldr        r1, [sb]
00004790: 03 00 51 e3 cmp        r1, #3
00004794: 29 00 00 3a blo        #0x4840
00004798: 04 10 a0 e3 mov        r1, #4
0000479C: 58 f0 ff eb bl         #0x904
000047A0: 44 11 9f e5 ldr        r1, [pc, #0x144] ; [0x000048EC]=0x00004B88
000047A4: 44 21 9f e5 ldr        r2, [pc, #0x144] ; [0x000048F0]=0x00004BBC
000047A8: 44 31 9f e5 ldr        r3, [pc, #0x144] ; [0x000048F4]=0x000038D4
000047AC: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000933C; "'[ff14dmg] memory query self-test: heap "
000047B0: 31 00 4b e5 strb       r0, [fp, #-0x31]
000047B4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00009378; 'ff14_damage_text::probe'
000047B8: 38 01 9f e5 ldr        r0, [pc, #0x138] ; [0x000048F8]=0x0000ACA0
000047BC: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00008098; 'src/probe.rs'
000047C0: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F468]=0x00006564; relocated pointer -> plugin+0x00006564
000047C4: 24 00 0b e5 str        r0, [fp, #-0x24]
000047C8: 31 00 4b e2 sub        r0, fp, #0x31
000047CC: 28 00 0b e5 str        r0, [fp, #-0x28]
000047D0: 24 01 9f e5 ldr        r0, [pc, #0x124] ; [0x000048FC]=0x0000AC7C
000047D4: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F458]=0x00006A30; relocated pointer -> plugin+0x00006A30
000047D8: 2c 00 0b e5 str        r0, [fp, #-0x2c]
000047DC: 38 00 4b e2 sub        r0, fp, #0x38
000047E0: 30 00 0b e5 str        r0, [fp, #-0x30]
000047E4: 30 00 4b e2 sub        r0, fp, #0x30
000047E8: 38 00 8d e5 str        r0, [sp, #0x38]
000047EC: 17 00 a0 e3 mov        r0, #0x17
000047F0: 34 10 8d e5 str        r1, [sp, #0x34]
000047F4: 03 10 a0 e3 mov        r1, #3
000047F8: 28 10 8d e5 str        r1, [sp, #0x28]
000047FC: 0c 10 a0 e3 mov        r1, #0xc
00004800: 30 00 8d e5 str        r0, [sp, #0x30]
00004804: 18 00 8d e5 str        r0, [sp, #0x18]
00004808: 55 00 a0 e3 mov        r0, #0x55
0000480C: 24 10 8d e5 str        r1, [sp, #0x24]
00004810: 00 10 a0 e3 mov        r1, #0
00004814: 0c 00 8d e5 str        r0, [sp, #0xc]
00004818: 01 00 a0 e3 mov        r0, #1
0000481C: 08 00 8d e5 str        r0, [sp, #8]
00004820: 1d 00 4b e2 sub        r0, fp, #0x1d
00004824: 1c 10 8d e5 str        r1, [sp, #0x1c]
00004828: 10 10 8d e5 str        r1, [sp, #0x10]
0000482C: 08 10 8d e2 add        r1, sp, #8
00004830: 2c 20 8d e5 str        r2, [sp, #0x2c]
00004834: 20 30 8d e5 str        r3, [sp, #0x20]
00004838: 14 20 8d e5 str        r2, [sp, #0x14]
0000483C: ec 03 00 eb bl         #0x57f4
00004840: 1c d0 4b e2 sub        sp, fp, #0x1c
00004844: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00004848: b0 00 9f e5 ldr        r0, [pc, #0xb0] ; [0x00004900]=0x00005834
0000484C: 1d 20 4b e2 sub        r2, fp, #0x1d
00004850: ac 30 9f e5 ldr        r3, [pc, #0xac] ; [0x00004904]=0x0000AA6C
00004854: ac 10 9f e5 ldr        r1, [pc, #0xac] ; [0x00004908]=0x0000AA78
00004858: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000A094; 'Failed to initialize logger'
0000485C: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F2D0
00004860: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F2E0; relocated pointer -> plugin+0x0000800D
00004864: 00 10 8d e5 str        r1, [sp]
00004868: 1b 10 a0 e3 mov        r1, #0x1b
0000486C: a9 08 00 eb bl         #0x6b18
00004870: 98 30 01 00 muleq      r1, r8, r0
00004874: 90 cc ff ff .byte      0x90, 0xcc, 0xff, 0xff
00004878: a0 bf ff ff .byte      0xa0, 0xbf, 0xff, 0xff
0000487C: 14 de ff ff .byte      0x14, 0xde, 0xff, 0xff
00004880: e0 da ff ff .byte      0xe0, 0xda, 0xff, 0xff
00004884: 20 db ff ff .byte      0x20, 0xdb, 0xff, 0xff
00004888: a0 b1 00 00 andeq      fp, r0, r0, lsr #3
0000488C: 71 4d 00 00 andeq      r4, r0, r1, ror sp
00004890: 35 3d 00 00 andeq      r3, r0, r5, lsr sp
00004894: 2d 4d 00 00 andeq      r4, r0, sp, lsr #26
00004898: 78 b1 00 00 andeq      fp, r0, r8, ror r1
0000489C: d3 4d 00 00 ldrdeq     r4, r5, [r0], -r3
000048A0: aa 3c 00 00 andeq      r3, r0, sl, lsr #25
000048A4: ae 3c 00 00 andeq      r3, r0, lr, lsr #25
000048A8: a0 b0 00 00 andeq      fp, r0, r0, lsr #1
000048AC: 9a 4c 00 00 muleq      r0, sl, ip
000048B0: 9c 5b 00 00 muleq      r0, ip, fp
000048B4: ff 4b 00 00 strdeq     r4, r5, [r0], -pc
000048B8: a5 3a 00 00 andeq      r3, r0, r5, lsr #21
000048BC: c8 8a 00 00 andeq      r8, r0, r8, asr #21
000048C0: cc ae 00 00 andeq      sl, r0, ip, asr #29
000048C4: 0f 4b 00 00 andeq      r4, r0, pc, lsl #22
000048C8: 21 4b 00 00 andeq      r4, r0, r1, lsr #22
000048CC: ec 89 00 00 andeq      r8, r0, ip, ror #19
000048D0: 2d 49 00 00 andeq      r4, r0, sp, lsr #18
000048D4: 30 59 00 00 andeq      r5, r0, r0, lsr sb
000048D8: 0c 4b 00 00 andeq      r4, r0, ip, lsl #22
000048DC: b7 4a 00 00 strheq     r4, [r0], -r7
000048E0: 8e 39 00 00 andeq      r3, r0, lr, lsl #19
000048E4: f0 4a 00 00 strdeq     r4, r5, [r0], -r0
000048E8: 84 ad 00 00 andeq      sl, r0, r4, lsl #27
000048EC: 88 4b 00 00 andeq      r4, r0, r8, lsl #23
000048F0: bc 4b 00 00 strheq     r4, [r0], -ip
000048F4: d4 38 00 00 ldrdeq     r3, r4, [r0], -r4
000048F8: a0 ac 00 00 andeq      sl, r0, r0, lsr #25
000048FC: 7c ac 00 00 andeq      sl, r0, ip, ror ip
00004900: 34 58 00 00 andeq      r5, r0, r4, lsr r8
00004904: 6c aa 00 00 andeq      sl, r0, ip, ror #20
00004908: 78 aa 00 00 andeq      sl, r0, r8, ror sl

forge_onLoad:
0000490C: 00 48 2d e9 push       {fp, lr}
00004910: 0d b0 a0 e1 mov        fp, sp
00004914: 01 10 a0 e3 mov        r1, #1
00004918: b4 10 c0 e1 strh       r1, [r0, #4]
0000491C: 01 10 00 e3 movw       r1, #1
00004920: 04 10 40 e3 movt       r1, #4 ; constant=0x00040001
00004924: 00 10 80 e5 str        r1, [r0]
00004928: 00 88 bd e8 pop        {fp, pc}
0000492C: 00 48 2d e9 push       {fp, lr}
00004930: 0d b0 a0 e1 mov        fp, sp
00004934: 00 48 bd e8 pop        {fp, lr}
00004938: 8f 0b 00 ea b          #0x777c ; igGetFont@plt
0000493C: 00 48 2d e9 push       {fp, lr}
00004940: 0d b0 a0 e1 mov        fp, sp
00004944: 00 48 bd e8 pop        {fp, lr}
00004948: 5b 0b 00 ea b          #0x76bc ; forge_mem_getMainHeapAddr@plt
0000494C: 00 48 2d e9 push       {fp, lr}
00004950: 0d b0 a0 e1 mov        fp, sp
00004954: 00 48 bd e8 pop        {fp, lr}
00004958: 7e 0b 00 ea b          #0x7758 ; forge_mem_getMainTextAddr@plt
0000495C: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00004960: 1c b0 8d e2 add        fp, sp, #0x1c
00004964: 04 d0 4d e2 sub        sp, sp, #4
00004968: 02 e0 a0 e1 mov        lr, r2
0000496C: 04 20 90 e5 ldr        r2, [r0, #4]
00004970: 00 00 52 e3 cmp        r2, #0
00004974: 3e 00 00 0a beq        #0x4a74
00004978: 08 40 90 e5 ldr        r4, [r0, #8]
0000497C: 01 80 a0 e1 mov        r8, r1
00004980: 01 10 42 e2 sub        r1, r2, #1
00004984: 0e a0 a0 e1 mov        sl, lr
00004988: 04 30 51 e0 subs       r3, r1, r4
0000498C: 00 30 a0 33 movlo      r3, #0
00004990: 0e 00 53 e1 cmp        r3, lr
00004994: 03 a0 a0 31 movlo      sl, r3
00004998: 04 10 9a e0 adds       r1, sl, r4
0000499C: 37 00 00 2a bhs        #0x4a80
000049A0: 02 00 51 e1 cmp        r1, r2
000049A4: 35 00 00 8a bhi        #0x4a80
000049A8: 00 90 90 e5 ldr        sb, [r0]
000049AC: 00 00 5a e3 cmp        sl, #0
000049B0: 2a 00 00 0a beq        #0x4a60
000049B4: 03 00 5e e1 cmp        lr, r3
000049B8: 01 70 4a e2 sub        r7, sl, #1
000049BC: 0e 30 a0 31 movlo      r3, lr
000049C0: 07 00 53 e1 cmp        r3, r7
000049C4: 00 90 8d e5 str        sb, [sp]
000049C8: 04 90 89 e0 add        sb, sb, r4
000049CC: 07 30 a0 21 movhs      r3, r7
000049D0: 01 50 83 e2 add        r5, r3, #1
000049D4: 09 40 a0 e1 mov        r4, sb
000049D8: 0a 60 a0 e1 mov        r6, sl
000049DC: 08 70 a0 e1 mov        r7, r8
000049E0: 10 00 55 e3 cmp        r5, #0x10
000049E4: 10 00 00 9a bls        #0x4a2c
000049E8: 0f 70 15 e2 ands       r7, r5, #0xf
000049EC: 03 30 e0 e1 mvn        r3, r3
000049F0: 10 70 00 03 movweq     r7, #0x10
000049F4: 07 50 45 e0 sub        r5, r5, r7
000049F8: 5f 0e c3 f2 vmov.i8    q8, #0x3f
000049FC: 07 30 83 e0 add        r3, r3, r7
00004A00: 05 70 88 e0 add        r7, r8, r5
00004A04: 05 60 4a e0 sub        r6, sl, r5
00004A08: 05 40 89 e0 add        r4, sb, r5
00004A0C: 09 50 a0 e1 mov        r5, sb
00004A10: 08 c0 a0 e1 mov        ip, r8
00004A14: 0d 2a 6c f4 vld1.8     {d18, d19}, [ip]!
00004A18: 10 30 93 e2 adds       r3, r3, #0x10
00004A1C: 62 41 f1 f3 vceq.i8    q10, q9, #0
00004A20: f4 21 60 f3 vbit       q9, q8, q10
00004A24: 0d 2a 45 f4 vst1.8     {d18, d19}, [r5]!
00004A28: f9 ff ff 1a bne        #0x4a14
00004A2C: 0a 50 89 e0 add        r5, sb, sl
00004A30: 00 90 9d e5 ldr        sb, [sp]
00004A34: 0e c0 88 e0 add        ip, r8, lr
00004A38: 00 00 56 e3 cmp        r6, #0
00004A3C: 0c 00 57 11 cmpne      r7, ip
00004A40: 06 00 00 0a beq        #0x4a60
00004A44: 01 30 d7 e4 ldrb       r3, [r7], #1
00004A48: 01 60 46 e2 sub        r6, r6, #1
00004A4C: 00 00 53 e3 cmp        r3, #0
00004A50: 3f 30 00 03 movweq     r3, #0x3f
00004A54: 01 30 c4 e4 strb       r3, [r4], #1
00004A58: 05 00 54 e1 cmp        r4, r5
00004A5C: f5 ff ff 1a bne        #0x4a38
00004A60: 02 00 51 e1 cmp        r1, r2
00004A64: 08 10 80 e5 str        r1, [r0, #8]
00004A68: 08 00 00 2a bhs        #0x4a90
00004A6C: 00 00 a0 e3 mov        r0, #0
00004A70: 01 00 c9 e7 strb       r0, [sb, r1]
00004A74: 00 00 a0 e3 mov        r0, #0
00004A78: 1c d0 4b e2 sub        sp, fp, #0x1c
00004A7C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00004A80: 20 30 9f e5 ldr        r3, [pc, #0x20] ; [0x00004AA8]=0x0000A888
00004A84: 04 00 a0 e1 mov        r0, r4
00004A88: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F318; relocated pointer -> plugin+0x00008484
00004A8C: d0 06 00 eb bl         #0x65d4
00004A90: 14 30 9f e5 ldr        r3, [pc, #0x14] ; [0x00004AAC]=0x0000A864
00004A94: 01 00 a0 e1 mov        r0, r1
00004A98: 02 10 a0 e1 mov        r1, r2
00004A9C: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F308; relocated pointer -> plugin+0x00008484
00004AA0: 03 20 a0 e1 mov        r2, r3
00004AA4: f2 08 00 eb bl         #0x6e74
00004AA8: 88 a8 00 00 andeq      sl, r0, r8, lsl #17
00004AAC: 64 a8 00 00 andeq      sl, r0, r4, ror #16
00004AB0: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
00004AB4: 18 b0 8d e2 add        fp, sp, #0x18
00004AB8: 08 d0 4d e2 sub        sp, sp, #8
00004ABC: 00 50 a0 e3 mov        r5, #0
00004AC0: 80 00 51 e3 cmp        r1, #0x80
00004AC4: 04 50 8d e5 str        r5, [sp, #4]
00004AC8: 07 00 00 2a bhs        #0x4aec
00004ACC: 04 10 cd e5 strb       r1, [sp, #4]
00004AD0: 01 30 a0 e3 mov        r3, #1
00004AD4: 00 90 a0 e3 mov        sb, #0
00004AD8: 00 80 a0 e3 mov        r8, #0
00004ADC: 04 20 90 e5 ldr        r2, [r0, #4]
00004AE0: 00 00 52 e3 cmp        r2, #0
00004AE4: 31 00 00 1a bne        #0x4bb0
00004AE8: 1f 00 00 ea b          #0x4b6c
00004AEC: 7f 73 e0 e3 mvn        r7, #0xfc000001
00004AF0: 01 30 a0 e1 mov        r3, r1
00004AF4: 17 33 df e7 bfi        r3, r7, #6, #0x1a
00004AF8: 21 23 a0 e1 lsr        r2, r1, #6
00004AFC: 02 0b 51 e3 cmp        r1, #0x800
00004B00: 0a 00 00 2a bhs        #0x4b30
00004B04: 05 30 cd e5 strb       r3, [sp, #5]
00004B08: c0 20 82 e3 orr        r2, r2, #0xc0
00004B0C: 04 20 cd e5 strb       r2, [sp, #4]
00004B10: 02 30 a0 e3 mov        r3, #2
00004B14: 00 90 a0 e3 mov        sb, #0
00004B18: 01 50 a0 e3 mov        r5, #1
00004B1C: 00 80 a0 e3 mov        r8, #0
00004B20: 04 20 90 e5 ldr        r2, [r0, #4]
00004B24: 00 00 52 e3 cmp        r2, #0
00004B28: 20 00 00 1a bne        #0x4bb0
00004B2C: 0e 00 00 ea b          #0x4b6c
00004B30: 17 23 df e7 bfi        r2, r7, #6, #0x1a
00004B34: 21 66 a0 e1 lsr        r6, r1, #0xc
00004B38: 21 58 b0 e1 lsrs       r5, r1, #0x10
00004B3C: 0d 00 00 1a bne        #0x4b78
00004B40: 06 30 cd e5 strb       r3, [sp, #6]
00004B44: 03 30 a0 e3 mov        r3, #3
00004B48: 05 20 cd e5 strb       r2, [sp, #5]
00004B4C: e0 20 86 e3 orr        r2, r6, #0xe0
00004B50: 04 20 cd e5 strb       r2, [sp, #4]
00004B54: 01 90 a0 e3 mov        sb, #1
00004B58: 00 50 a0 e3 mov        r5, #0
00004B5C: 00 80 a0 e3 mov        r8, #0
00004B60: 04 20 90 e5 ldr        r2, [r0, #4]
00004B64: 00 00 52 e3 cmp        r2, #0
00004B68: 10 00 00 1a bne        #0x4bb0
00004B6C: 00 00 a0 e3 mov        r0, #0
00004B70: 18 d0 4b e2 sub        sp, fp, #0x18
00004B74: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
00004B78: 0f 50 e0 e3 mvn        r5, #0xf
00004B7C: 07 30 cd e5 strb       r3, [sp, #7]
00004B80: 21 59 85 e1 orr        r5, r5, r1, lsr #18
00004B84: 04 50 cd e5 strb       r5, [sp, #4]
00004B88: 04 30 a0 e3 mov        r3, #4
00004B8C: 01 80 a0 e3 mov        r8, #1
00004B90: 00 50 a0 e3 mov        r5, #0
00004B94: 00 90 a0 e3 mov        sb, #0
00004B98: 17 63 df e7 bfi        r6, r7, #6, #0x1a
00004B9C: 06 20 cd e5 strb       r2, [sp, #6]
00004BA0: 05 60 cd e5 strb       r6, [sp, #5]
00004BA4: 04 20 90 e5 ldr        r2, [r0, #4]
00004BA8: 00 00 52 e3 cmp        r2, #0
00004BAC: ee ff ff 0a beq        #0x4b6c
00004BB0: 08 e0 90 e5 ldr        lr, [r0, #8]
00004BB4: 01 40 42 e2 sub        r4, r2, #1
00004BB8: 0e 70 54 e0 subs       r7, r4, lr
00004BBC: 00 70 a0 33 movlo      r7, #0
00004BC0: 03 00 57 e1 cmp        r7, r3
00004BC4: 03 70 a0 21 movhs      r7, r3
00004BC8: 0e c0 97 e0 adds       ip, r7, lr
00004BCC: 34 00 00 2a bhs        #0x4ca4
00004BD0: 02 00 5c e1 cmp        ip, r2
00004BD4: 32 00 00 8a bhi        #0x4ca4
00004BD8: 00 60 90 e5 ldr        r6, [r0]
00004BDC: 0e 00 54 e1 cmp        r4, lr
00004BE0: 27 00 00 9a bls        #0x4c84
00004BE4: 04 40 dd e5 ldrb       r4, [sp, #4]
00004BE8: 0e 30 86 e0 add        r3, r6, lr
00004BEC: 00 00 54 e3 cmp        r4, #0
00004BF0: 3f 40 00 03 movweq     r4, #0x3f
00004BF4: 01 00 57 e3 cmp        r7, #1
00004BF8: 00 40 c3 e5 strb       r4, [r3]
00004BFC: 20 00 00 0a beq        #0x4c84
00004C00: 80 00 51 e3 cmp        r1, #0x80
00004C04: 1e 00 00 3a blo        #0x4c84
00004C08: 05 10 dd e5 ldrb       r1, [sp, #5]
00004C0C: 00 00 51 e3 cmp        r1, #0
00004C10: 3f 10 00 03 movweq     r1, #0x3f
00004C14: 01 10 c3 e5 strb       r1, [r3, #1]
00004C18: 02 10 47 e2 sub        r1, r7, #2
00004C1C: 11 1f 6f e1 clz        r1, r1
00004C20: a1 12 a0 e1 lsr        r1, r1, #5
00004C24: 05 10 91 e1 orrs       r1, r1, r5
00004C28: 15 00 00 1a bne        #0x4c84
00004C2C: 06 10 dd e5 ldrb       r1, [sp, #6]
00004C30: 00 00 51 e3 cmp        r1, #0
00004C34: 3f 10 00 03 movweq     r1, #0x3f
00004C38: 02 10 c3 e5 strb       r1, [r3, #2]
00004C3C: 03 10 47 e2 sub        r1, r7, #3
00004C40: 11 1f 6f e1 clz        r1, r1
00004C44: a1 12 a0 e1 lsr        r1, r1, #5
00004C48: 09 10 91 e1 orrs       r1, r1, sb
00004C4C: 0c 00 00 1a bne        #0x4c84
00004C50: 07 10 dd e5 ldrb       r1, [sp, #7]
00004C54: 00 00 51 e3 cmp        r1, #0
00004C58: 3f 10 00 03 movweq     r1, #0x3f
00004C5C: 03 10 c3 e5 strb       r1, [r3, #3]
00004C60: 04 10 47 e2 sub        r1, r7, #4
00004C64: 11 1f 6f e1 clz        r1, r1
00004C68: a1 12 a0 e1 lsr        r1, r1, #5
00004C6C: 08 10 91 e1 orrs       r1, r1, r8
00004C70: 03 00 00 1a bne        #0x4c84
00004C74: 08 10 dd e5 ldrb       r1, [sp, #8]
00004C78: 00 00 51 e3 cmp        r1, #0
00004C7C: 3f 10 00 03 movweq     r1, #0x3f
00004C80: 04 10 c3 e5 strb       r1, [r3, #4]
00004C84: 02 00 5c e1 cmp        ip, r2
00004C88: 08 c0 80 e5 str        ip, [r0, #8]
00004C8C: 09 00 00 2a bhs        #0x4cb8
00004C90: 00 00 a0 e3 mov        r0, #0
00004C94: 0c 00 c6 e7 strb       r0, [r6, ip]
00004C98: 00 00 a0 e3 mov        r0, #0
00004C9C: 18 d0 4b e2 sub        sp, fp, #0x18
00004CA0: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
00004CA4: 24 30 9f e5 ldr        r3, [pc, #0x24] ; [0x00004CD0]=0x0000A660
00004CA8: 0e 00 a0 e1 mov        r0, lr
00004CAC: 0c 10 a0 e1 mov        r1, ip
00004CB0: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F318; relocated pointer -> plugin+0x00008484
00004CB4: 46 06 00 eb bl         #0x65d4
00004CB8: 14 30 9f e5 ldr        r3, [pc, #0x14] ; [0x00004CD4]=0x0000A63C
00004CBC: 0c 00 a0 e1 mov        r0, ip
00004CC0: 02 10 a0 e1 mov        r1, r2
00004CC4: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F308; relocated pointer -> plugin+0x00008484
00004CC8: 03 20 a0 e1 mov        r2, r3
00004CCC: 68 08 00 eb bl         #0x6e74
00004CD0: 60 a6 00 00 andeq      sl, r0, r0, ror #12
00004CD4: 3c a6 00 00 andeq      sl, r0, ip, lsr r6
00004CD8: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00004CDC: 1c b0 8d e2 add        fp, sp, #0x1c
00004CE0: 04 d0 4d e2 sub        sp, sp, #4
00004CE4: 02 30 a0 e1 mov        r3, r2
00004CE8: 01 20 a0 e1 mov        r2, r1
00004CEC: 01 00 13 e3 tst        r3, #1
00004CF0: 04 00 00 1a bne        #0x4d08
00004CF4: 50 11 9f e5 ldr        r1, [pc, #0x150] ; [0x00004E4C]=0x0000A628
00004CF8: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F328
00004CFC: 1c d0 4b e2 sub        sp, fp, #0x1c
00004D00: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00004D04: 7f 05 00 ea b          #0x6308
00004D08: 04 80 90 e5 ldr        r8, [r0, #4]
00004D0C: 00 00 58 e3 cmp        r8, #0
00004D10: 3e 00 00 0a beq        #0x4e10
00004D14: 08 e0 90 e5 ldr        lr, [r0, #8]
00004D18: 01 10 48 e2 sub        r1, r8, #1
00004D1C: a3 90 a0 e1 lsr        sb, r3, #1
00004D20: 0e 40 51 e0 subs       r4, r1, lr
00004D24: 09 a0 a0 e1 mov        sl, sb
00004D28: 00 40 a0 33 movlo      r4, #0
00004D2C: 09 00 54 e1 cmp        r4, sb
00004D30: 04 a0 a0 31 movlo      sl, r4
00004D34: 0e 10 9a e0 adds       r1, sl, lr
00004D38: 37 00 00 2a bhs        #0x4e1c
00004D3C: 08 00 51 e1 cmp        r1, r8
00004D40: 35 00 00 8a bhi        #0x4e1c
00004D44: 00 c0 90 e5 ldr        ip, [r0]
00004D48: 00 00 5a e3 cmp        sl, #0
00004D4C: 2a 00 00 0a beq        #0x4dfc
00004D50: 04 00 59 e1 cmp        sb, r4
00004D54: 0e e0 8c e0 add        lr, ip, lr
00004D58: 01 30 4a e2 sub        r3, sl, #1
00004D5C: 09 40 a0 31 movlo      r4, sb
00004D60: 03 00 54 e1 cmp        r4, r3
00004D64: 0a 50 a0 e1 mov        r5, sl
00004D68: 03 40 a0 21 movhs      r4, r3
00004D6C: 0e 30 a0 e1 mov        r3, lr
00004D70: 02 60 a0 e1 mov        r6, r2
00004D74: 0f 00 54 e3 cmp        r4, #0xf
00004D78: 13 00 00 9a bls        #0x4dcc
00004D7C: 01 30 84 e2 add        r3, r4, #1
00004D80: 04 60 e0 e1 mvn        r6, r4
00004D84: 0f 70 13 e2 ands       r7, r3, #0xf
00004D88: 5f 0e c3 f2 vmov.i8    q8, #0x3f
00004D8C: 10 70 00 03 movweq     r7, #0x10
00004D90: 07 30 43 e0 sub        r3, r3, r7
00004D94: 07 40 86 e0 add        r4, r6, r7
00004D98: 03 60 82 e0 add        r6, r2, r3
00004D9C: 03 50 4a e0 sub        r5, sl, r3
00004DA0: 03 30 8e e0 add        r3, lr, r3
00004DA4: 00 c0 8d e5 str        ip, [sp]
00004DA8: 0e 70 a0 e1 mov        r7, lr
00004DAC: 02 c0 a0 e1 mov        ip, r2
00004DB0: 0d 2a 6c f4 vld1.8     {d18, d19}, [ip]!
00004DB4: 10 40 94 e2 adds       r4, r4, #0x10
00004DB8: 62 41 f1 f3 vceq.i8    q10, q9, #0
00004DBC: f4 21 60 f3 vbit       q9, q8, q10
00004DC0: 0d 2a 47 f4 vst1.8     {d18, d19}, [r7]!
00004DC4: f9 ff ff 1a bne        #0x4db0
00004DC8: 00 c0 9d e5 ldr        ip, [sp]
00004DCC: 09 40 82 e0 add        r4, r2, sb
00004DD0: 0a 70 8e e0 add        r7, lr, sl
00004DD4: 00 00 55 e3 cmp        r5, #0
00004DD8: 04 00 56 11 cmpne      r6, r4
00004DDC: 06 00 00 0a beq        #0x4dfc
00004DE0: 01 20 d6 e4 ldrb       r2, [r6], #1
00004DE4: 01 50 45 e2 sub        r5, r5, #1
00004DE8: 00 00 52 e3 cmp        r2, #0
00004DEC: 3f 20 00 03 movweq     r2, #0x3f
00004DF0: 01 20 c3 e4 strb       r2, [r3], #1
00004DF4: 07 00 53 e1 cmp        r3, r7
00004DF8: f5 ff ff 1a bne        #0x4dd4
00004DFC: 08 00 51 e1 cmp        r1, r8
00004E00: 08 10 80 e5 str        r1, [r0, #8]
00004E04: 09 00 00 2a bhs        #0x4e30
00004E08: 00 00 a0 e3 mov        r0, #0
00004E0C: 01 00 cc e7 strb       r0, [ip, r1]
00004E10: 00 00 a0 e3 mov        r0, #0
00004E14: 1c d0 4b e2 sub        sp, fp, #0x1c
00004E18: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00004E1C: 20 30 9f e5 ldr        r3, [pc, #0x20] ; [0x00004E44]=0x0000A4E8
00004E20: 0e 00 a0 e1 mov        r0, lr
00004E24: 08 20 a0 e1 mov        r2, r8
00004E28: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F318; relocated pointer -> plugin+0x00008484
00004E2C: e8 05 00 eb bl         #0x65d4
00004E30: 10 20 9f e5 ldr        r2, [pc, #0x10] ; [0x00004E48]=0x0000A4C4
00004E34: 01 00 a0 e1 mov        r0, r1
00004E38: 08 10 a0 e1 mov        r1, r8
00004E3C: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000F308; relocated pointer -> plugin+0x00008484
00004E40: 0b 08 00 eb bl         #0x6e74
00004E44: e8 a4 00 00 andeq      sl, r0, r8, ror #9
00004E48: c4 a4 00 00 andeq      sl, r0, r4, asr #9
00004E4C: 28 a6 00 00 andeq      sl, r0, r8, lsr #12
00004E50: 00 48 2d e9 push       {fp, lr}
00004E54: 0d b0 a0 e1 mov        fp, sp
00004E58: 00 48 bd e8 pop        {fp, lr}
00004E5C: 43 0a 00 ea b          #0x7770 ; igGetBackgroundDrawList_Nil@plt
00004E60: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00004E64: 10 b0 8d e2 add        fp, sp, #0x10
00004E68: 18 d0 4d e2 sub        sp, sp, #0x18
00004E6C: 00 10 91 e5 ldr        r1, [r1]
00004E70: 00 60 a0 e3 mov        r6, #0
00004E74: 00 00 90 e5 ldr        r0, [r0]
00004E78: 10 50 9b e5 ldr        r5, [fp, #0x10]
00004E7C: 14 40 9b e5 ldr        r4, [fp, #0x14]
00004E80: 0c c0 9b e5 ldr        ip, [fp, #0xc]
00004E84: 08 e0 9b e5 ldr        lr, [fp, #8]
00004E88: 04 40 85 e0 add        r4, r5, r4
00004E8C: 00 e0 8d e5 str        lr, [sp]
00004E90: 04 c0 8d e5 str        ip, [sp, #4]
00004E94: 08 50 8d e5 str        r5, [sp, #8]
00004E98: 0c 40 8d e5 str        r4, [sp, #0xc]
00004E9C: 10 60 8d e5 str        r6, [sp, #0x10]
00004EA0: 14 60 8d e5 str        r6, [sp, #0x14]
00004EA4: 1f 0a 00 eb bl         #0x7728 ; ImDrawList_AddText_FontPtr@plt
00004EA8: 10 d0 4b e2 sub        sp, fp, #0x10
00004EAC: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00004EB0: 00 48 2d e9 push       {fp, lr}
00004EB4: 0d b0 a0 e1 mov        fp, sp
00004EB8: 24 00 9f e5 ldr        r0, [pc, #0x24] ; [0x00004EE4]=0x000051F3
00004EBC: 24 10 9f e5 ldr        r1, [pc, #0x24] ; [0x00004EE8]=0x0000A474
00004EC0: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000A0BB
00004EC4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F340
00004EC8: 22 02 00 eb bl         #0x5758
00004ECC: 00 00 50 e3 cmp        r0, #0
00004ED0: 14 20 9f 05 ldreq      r2, [pc, #0x14] ; [0x00004EEC]=0x0000A574
00004ED4: 05 10 a0 03 moveq      r1, #5
00004ED8: 02 20 9f 07 ldreq      r2, [pc, r2] ; [0x0000F454]=0x000173D0; relocated pointer -> plugin+0x000173D0
00004EDC: 00 10 82 05 streq      r1, [r2]
00004EE0: 00 88 bd e8 pop        {fp, pc}
00004EE4: f3 51 00 00 strdeq     r5, r6, [r0], -r3
00004EE8: 74 a4 00 00 andeq      sl, r0, r4, ror r4
00004EEC: 74 a5 00 00 andeq      sl, r0, r4, ror r5
00004EF0: 00 48 2d e9 push       {fp, lr}
00004EF4: 0d b0 a0 e1 mov        fp, sp
00004EF8: 00 48 bd e8 pop        {fp, lr}
00004EFC: 03 0a 00 ea b          #0x7710 ; igTreePop@plt
00004F00: 00 48 2d e9 push       {fp, lr}
00004F04: 0d b0 a0 e1 mov        fp, sp
00004F08: 00 48 bd e8 pop        {fp, lr}
00004F0C: 0e 0a 00 ea b          #0x774c ; igTreeNode_Str@plt
00004F10: 00 48 2d e9 push       {fp, lr}
00004F14: 0d b0 a0 e1 mov        fp, sp
00004F18: 03 c0 a0 e1 mov        ip, r3
00004F1C: 02 10 a0 e1 mov        r1, r2
00004F20: 0c e0 9b e5 ldr        lr, [fp, #0xc]
00004F24: 00 20 a0 e3 mov        r2, #0
00004F28: 08 30 9b e5 ldr        r3, [fp, #8]
00004F2C: 08 20 8b e5 str        r2, [fp, #8]
00004F30: 0c 20 a0 e1 mov        r2, ip
00004F34: 0c e0 8b e5 str        lr, [fp, #0xc]
00004F38: 00 48 bd e8 pop        {fp, lr}
00004F3C: d2 09 00 ea b          #0x768c ; igSliderFloat@plt
00004F40: 00 48 2d e9 push       {fp, lr}
00004F44: 0d b0 a0 e1 mov        fp, sp
00004F48: 00 48 bd e8 pop        {fp, lr}
00004F4C: 04 0a 00 ea b          #0x7764 ; igGetIO_Nil@plt
00004F50: 00 48 2d e9 push       {fp, lr}
00004F54: 0d b0 a0 e1 mov        fp, sp
00004F58: 02 10 a0 e1 mov        r1, r2
00004F5C: 03 20 a0 e1 mov        r2, r3
00004F60: 00 48 bd e8 pop        {fp, lr}
00004F64: e6 09 00 ea b          #0x7704 ; igRadioButton_IntPtr@plt
00004F68: 00 48 2d e9 push       {fp, lr}
00004F6C: 0d b0 a0 e1 mov        fp, sp
00004F70: 01 10 80 e0 add        r1, r0, r1
00004F74: 00 48 bd e8 pop        {fp, lr}
00004F78: d5 09 00 ea b          #0x76d4 ; igTextUnformatted@plt
00004F7C: 00 48 2d e9 push       {fp, lr}
00004F80: 0d b0 a0 e1 mov        fp, sp
00004F84: 02 10 a0 e1 mov        r1, r2
00004F88: 03 20 a0 e1 mov        r2, r3
00004F8C: 00 48 bd e8 pop        {fp, lr}
00004F90: d2 09 00 ea b          #0x76e0 ; igButton@plt
00004F94: 00 48 2d e9 push       {fp, lr}
00004F98: 0d b0 a0 e1 mov        fp, sp
00004F9C: 02 10 a0 e1 mov        r1, r2
00004FA0: 00 48 bd e8 pop        {fp, lr}
00004FA4: c7 09 00 ea b          #0x76c8 ; igCheckbox@plt
00004FA8: 70 4c 2d e9 push       {r4, r5, r6, sl, fp, lr}
00004FAC: 10 b0 8d e2 add        fp, sp, #0x10
00004FB0: 86 df 4d e2 sub        sp, sp, #0x218
00004FB4: 20 50 91 e5 ldr        r5, [r1, #0x20]
00004FB8: 01 40 a0 e1 mov        r4, r1
00004FBC: 0c 10 8f e2 add        r1, pc, #0xc ; plugin+0x00004FD0
00004FC0: 01 00 45 e2 sub        r0, r5, #1
00004FC4: 05 60 a0 e1 mov        r6, r5
00004FC8: 00 01 91 e7 ldr        r0, [r1, r0, lsl #2]
00004FCC: 00 f0 81 e0 add        pc, r1, r0
00004FD0: 50 00 00 00 andeq      r0, r0, r0, asr r0
00004FD4: 18 00 00 00 andeq      r0, r0, r8, lsl r0
00004FD8: 38 00 00 00 andeq      r0, r0, r8, lsr r0
00004FDC: 14 00 00 00 andeq      r0, r0, r4, lsl r0
00004FE0: 14 00 00 00 andeq      r0, r0, r4, lsl r0
00004FE4: 00 60 a0 e3 mov        r6, #0
00004FE8: a4 09 00 eb bl         #0x7680 ; forge_log_getLevel@plt
00004FEC: 00 00 56 e1 cmp        r6, r0
00004FF0: 08 00 00 3a blo        #0x5018
00004FF4: a8 00 9f e5 ldr        r0, [pc, #0xa8] ; [0x000050A4]=0x000050BC
00004FF8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000A0BC
00004FFC: 05 00 80 e0 add        r0, r0, r5
00005000: 02 50 50 e5 ldrb       r5, [r0, #-2]
00005004: 07 00 00 ea b          #0x5028
00005008: 01 60 a0 e3 mov        r6, #1
0000500C: 9b 09 00 eb bl         #0x7680 ; forge_log_getLevel@plt
00005010: 00 00 56 e1 cmp        r6, r0
00005014: f6 ff ff 2a bhs        #0x4ff4
00005018: 10 d0 4b e2 sub        sp, fp, #0x10
0000501C: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
00005020: 96 09 00 eb bl         #0x7680 ; forge_log_getLevel@plt
00005024: 03 50 a0 e3 mov        r5, #3
00005028: 0d 60 a0 e1 mov        r6, sp
0000502C: 01 00 86 e2 add        r0, r6, #1
00005030: ff 11 00 e3 movw       r1, #0x1ff
00005034: 6d 08 00 eb bl         #0x71f0
00005038: 68 10 9f e5 ldr        r1, [pc, #0x68] ; [0x000050A8]=0x0000A308
0000503C: 00 30 a0 e3 mov        r3, #0
00005040: 64 20 9f e5 ldr        r2, [pc, #0x64] ; [0x000050AC]=0x00003D25
00005044: 64 00 9f e5 ldr        r0, [pc, #0x64] ; [0x000050B0]=0x000000A0
00005048: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F358
0000504C: 00 30 cd e5 strb       r3, [sp]
00005050: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00008D7D
00005054: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000050FC
00005058: 20 30 0b e5 str        r3, [fp, #-0x20]
0000505C: 02 3c a0 e3 mov        r3, #0x200
00005060: 14 00 0b e5 str        r0, [fp, #-0x14]
00005064: 24 30 0b e5 str        r3, [fp, #-0x24]
00005068: 2c 30 84 e2 add        r3, r4, #0x2c
0000506C: 1c 00 4b e2 sub        r0, fp, #0x1c
00005070: 1c 30 0b e5 str        r3, [fp, #-0x1c]
00005074: 18 00 0b e5 str        r0, [fp, #-0x18]
00005078: 28 00 4b e2 sub        r0, fp, #0x28
0000507C: 18 30 4b e2 sub        r3, fp, #0x18
00005080: 28 60 0b e5 str        r6, [fp, #-0x28]
00005084: 9f 04 00 eb bl         #0x6308
00005088: 24 10 9f e5 ldr        r1, [pc, #0x24] ; [0x000050B4]=0x00003757
0000508C: 05 00 a0 e1 mov        r0, r5
00005090: 28 20 1b e5 ldr        r2, [fp, #-0x28]
00005094: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000087F3
00005098: 93 09 00 eb bl         #0x76ec ; forge_log@plt
0000509C: 10 d0 4b e2 sub        sp, fp, #0x10
000050A0: 70 8c bd e8 pop        {r4, r5, r6, sl, fp, pc}
000050A4: bc 50 00 00 strheq     r5, [r0], -ip
000050A8: 08 a3 00 00 andeq      sl, r0, r8, lsl #6
000050AC: 25 3d 00 00 andeq      r3, r0, r5, lsr #26
000050B0: a0 00 00 00 andeq      r0, r0, r0, lsr #1
000050B4: 57 37 00 00 andeq      r3, r0, r7, asr r7
000050B8: 00 48 2d e9 push       {fp, lr}
000050BC: 0d b0 a0 e1 mov        fp, sp
000050C0: 00 88 bd e8 pop        {fp, pc}
000050C4: 10 4c 2d e9 push       {r4, sl, fp, lr}
000050C8: 08 b0 8d e2 add        fp, sp, #8
000050CC: 24 00 9f e5 ldr        r0, [pc, #0x24] ; [0x000050F8]=0x00004FE4
000050D0: 00 10 91 e5 ldr        r1, [r1]
000050D4: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000A0C0
000050D8: 01 00 80 e0 add        r0, r0, r1
000050DC: 01 40 50 e5 ldrb       r4, [r0, #-1]
000050E0: 66 09 00 eb bl         #0x7680 ; forge_log_getLevel@plt
000050E4: 00 10 a0 e3 mov        r1, #0
000050E8: 00 00 54 e1 cmp        r4, r0
000050EC: 01 10 00 23 movwhs     r1, #1
000050F0: 01 00 a0 e1 mov        r0, r1
000050F4: 10 8c bd e8 pop        {r4, sl, fp, pc}
000050F8: e4 4f 00 00 andeq      r4, r0, r4, ror #31
000050FC: 00 48 2d e9 push       {fp, lr}
00005100: 0d b0 a0 e1 mov        fp, sp
00005104: 00 00 90 e5 ldr        r0, [r0]
00005108: 00 48 bd e8 pop        {fp, lr}
0000510C: 0e 05 00 ea b          #0x654c
00005110: 30 48 2d e9 push       {r4, r5, fp, lr}
00005114: 08 b0 8d e2 add        fp, sp, #8
00005118: 92 df 4d e2 sub        sp, sp, #0x248
0000511C: 04 50 8d e2 add        r5, sp, #4
00005120: 00 40 a0 e1 mov        r4, r0
00005124: 01 00 85 e2 add        r0, r5, #1
00005128: ff 11 00 e3 movw       r1, #0x1ff
0000512C: 2f 08 00 eb bl         #0x71f0
00005130: 00 00 a0 e3 mov        r0, #0
00005134: 02 2c a0 e3 mov        r2, #0x200
00005138: 04 00 cd e5 strb       r0, [sp, #4]
0000513C: 44 00 0b e5 str        r0, [fp, #-0x44]
00005140: d0 00 c4 e1 ldrd       r0, r1, [r4]
00005144: 30 40 4b e2 sub        r4, fp, #0x30
00005148: 48 20 0b e5 str        r2, [fp, #-0x48]
0000514C: 4c 50 0b e5 str        r5, [fp, #-0x4c]
00005150: 40 00 0b e5 str        r0, [fp, #-0x40]
00005154: 05 00 91 e8 ldm        r1, {r0, r2}
00005158: 3c 00 0b e5 str        r0, [fp, #-0x3c]
0000515C: 08 00 91 e5 ldr        r0, [r1, #8]
00005160: 34 00 0b e5 str        r0, [fp, #-0x34]
00005164: 38 20 0b e5 str        r2, [fp, #-0x38]
00005168: 0c 00 91 e5 ldr        r0, [r1, #0xc]
0000516C: 74 30 9f e5 ldr        r3, [pc, #0x74] ; [0x000051E8]=0x000000C0
00005170: 74 50 9f e5 ldr        r5, [pc, #0x74] ; [0x000051EC]=0x00000078
00005174: 74 10 9f e5 ldr        r1, [pc, #0x74] ; [0x000051F0]=0x0000A200
00005178: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x00005240
0000517C: 70 20 9f e5 ldr        r2, [pc, #0x70] ; [0x000051F4]=0x00003715
00005180: 05 50 8f e0 add        r5, pc, r5 ; plugin+0x00005200
00005184: 30 00 0b e5 str        r0, [fp, #-0x30]
00005188: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F390
0000518C: 64 00 9f e5 ldr        r0, [pc, #0x64] ; [0x000051F8]=0x0000A2AC
00005190: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x000088AD
00005194: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F448]=0x00005934; relocated pointer -> plugin+0x00005934
00005198: 10 00 0b e5 str        r0, [fp, #-0x10]
0000519C: 18 00 0b e5 str        r0, [fp, #-0x18]
000051A0: 34 00 4b e2 sub        r0, fp, #0x34
000051A4: 1c 00 0b e5 str        r0, [fp, #-0x1c]
000051A8: 3c 00 4b e2 sub        r0, fp, #0x3c
000051AC: 24 00 0b e5 str        r0, [fp, #-0x24]
000051B0: 40 00 4b e2 sub        r0, fp, #0x40
000051B4: 20 30 0b e5 str        r3, [fp, #-0x20]
000051B8: 2c 30 4b e2 sub        r3, fp, #0x2c
000051BC: 2c 00 0b e5 str        r0, [fp, #-0x2c]
000051C0: 4c 00 4b e2 sub        r0, fp, #0x4c
000051C4: 14 40 0b e5 str        r4, [fp, #-0x14]
000051C8: 28 50 0b e5 str        r5, [fp, #-0x28]
000051CC: 4d 04 00 eb bl         #0x6308
000051D0: 24 10 9f e5 ldr        r1, [pc, #0x24] ; [0x000051FC]=0x0000360F
000051D4: 03 00 a0 e3 mov        r0, #3
000051D8: 4c 20 1b e5 ldr        r2, [fp, #-0x4c]
000051DC: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x000087F3
000051E0: 41 09 00 eb bl         #0x76ec ; forge_log@plt
000051E4: fe ff ff ea b          #0x51e4
000051E8: c0 00 00 00 andeq      r0, r0, r0, asr #1
000051EC: 78 00 00 00 andeq      r0, r0, r8, ror r0
000051F0: 00 a2 00 00 andeq      sl, r0, r0, lsl #4
000051F4: 15 37 00 00 andeq      r3, r0, r5, lsl r7
000051F8: ac a2 00 00 andeq      sl, r0, ip, lsr #5
000051FC: 0f 36 00 00 andeq      r3, r0, pc, lsl #12
00005200: 30 48 2d e9 push       {r4, r5, fp, lr}
00005204: 08 b0 8d e2 add        fp, sp, #8
00005208: 00 00 90 e5 ldr        r0, [r0]
0000520C: d0 40 c0 e1 ldrd       r4, r5, [r0]
00005210: 01 00 15 e3 tst        r5, #1
00005214: d0 00 c1 e1 ldrd       r0, r1, [r1]
00005218: 03 00 00 1a bne        #0x522c
0000521C: 04 20 a0 e1 mov        r2, r4
00005220: 05 30 a0 e1 mov        r3, r5
00005224: 30 48 bd e8 pop        {r4, r5, fp, lr}
00005228: 36 04 00 ea b          #0x6308
0000522C: 0c 30 91 e5 ldr        r3, [r1, #0xc]
00005230: a5 20 a0 e1 lsr        r2, r5, #1
00005234: 04 10 a0 e1 mov        r1, r4
00005238: 30 48 bd e8 pop        {r4, r5, fp, lr}
0000523C: 13 ff 2f e1 bx         r3
00005240: 00 48 2d e9 push       {fp, lr}
00005244: 0d b0 a0 e1 mov        fp, sp
00005248: 01 20 a0 e1 mov        r2, r1
0000524C: d0 00 c0 e1 ldrd       r0, r1, [r0]
00005250: 00 48 bd e8 pop        {fp, lr}
00005254: d6 04 00 ea b          #0x65b4
00005258: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0000525C: 1c b0 8d e2 add        fp, sp, #0x1c
00005260: 04 d0 4d e2 sub        sp, sp, #4
00005264: 02 e0 a0 e1 mov        lr, r2
00005268: 04 20 90 e5 ldr        r2, [r0, #4]
0000526C: 00 00 52 e3 cmp        r2, #0
00005270: 3e 00 00 0a beq        #0x5370
00005274: 08 40 90 e5 ldr        r4, [r0, #8]
00005278: 01 80 a0 e1 mov        r8, r1
0000527C: 01 10 42 e2 sub        r1, r2, #1
00005280: 0e a0 a0 e1 mov        sl, lr
00005284: 04 30 51 e0 subs       r3, r1, r4
00005288: 00 30 a0 33 movlo      r3, #0
0000528C: 0e 00 53 e1 cmp        r3, lr
00005290: 03 a0 a0 31 movlo      sl, r3
00005294: 04 10 9a e0 adds       r1, sl, r4
00005298: 37 00 00 2a bhs        #0x537c
0000529C: 02 00 51 e1 cmp        r1, r2
000052A0: 35 00 00 8a bhi        #0x537c
000052A4: 00 90 90 e5 ldr        sb, [r0]
000052A8: 00 00 5a e3 cmp        sl, #0
000052AC: 2a 00 00 0a beq        #0x535c
000052B0: 03 00 5e e1 cmp        lr, r3
000052B4: 01 70 4a e2 sub        r7, sl, #1
000052B8: 0e 30 a0 31 movlo      r3, lr
000052BC: 07 00 53 e1 cmp        r3, r7
000052C0: 00 90 8d e5 str        sb, [sp]
000052C4: 04 90 89 e0 add        sb, sb, r4
000052C8: 07 30 a0 21 movhs      r3, r7
000052CC: 01 50 83 e2 add        r5, r3, #1
000052D0: 09 40 a0 e1 mov        r4, sb
000052D4: 0a 60 a0 e1 mov        r6, sl
000052D8: 08 70 a0 e1 mov        r7, r8
000052DC: 10 00 55 e3 cmp        r5, #0x10
000052E0: 10 00 00 9a bls        #0x5328
000052E4: 0f 70 15 e2 ands       r7, r5, #0xf
000052E8: 03 30 e0 e1 mvn        r3, r3
000052EC: 10 70 00 03 movweq     r7, #0x10
000052F0: 07 50 45 e0 sub        r5, r5, r7
000052F4: 5f 0e c3 f2 vmov.i8    q8, #0x3f
000052F8: 07 30 83 e0 add        r3, r3, r7
000052FC: 05 70 88 e0 add        r7, r8, r5
00005300: 05 60 4a e0 sub        r6, sl, r5
00005304: 05 40 89 e0 add        r4, sb, r5
00005308: 09 50 a0 e1 mov        r5, sb
0000530C: 08 c0 a0 e1 mov        ip, r8
00005310: 0d 2a 6c f4 vld1.8     {d18, d19}, [ip]!
00005314: 10 30 93 e2 adds       r3, r3, #0x10
00005318: 62 41 f1 f3 vceq.i8    q10, q9, #0
0000531C: f4 21 60 f3 vbit       q9, q8, q10
00005320: 0d 2a 45 f4 vst1.8     {d18, d19}, [r5]!
00005324: f9 ff ff 1a bne        #0x5310
00005328: 0a 50 89 e0 add        r5, sb, sl
0000532C: 00 90 9d e5 ldr        sb, [sp]
00005330: 0e c0 88 e0 add        ip, r8, lr
00005334: 00 00 56 e3 cmp        r6, #0
00005338: 0c 00 57 11 cmpne      r7, ip
0000533C: 06 00 00 0a beq        #0x535c
00005340: 01 30 d7 e4 ldrb       r3, [r7], #1
00005344: 01 60 46 e2 sub        r6, r6, #1
00005348: 00 00 53 e3 cmp        r3, #0
0000534C: 3f 30 00 03 movweq     r3, #0x3f
00005350: 01 30 c4 e4 strb       r3, [r4], #1
00005354: 05 00 54 e1 cmp        r4, r5
00005358: f5 ff ff 1a bne        #0x5334
0000535C: 02 00 51 e1 cmp        r1, r2
00005360: 08 10 80 e5 str        r1, [r0, #8]
00005364: 08 00 00 2a bhs        #0x538c
00005368: 00 00 a0 e3 mov        r0, #0
0000536C: 01 00 c9 e7 strb       r0, [sb, r1]
00005370: 00 00 a0 e3 mov        r0, #0
00005374: 1c d0 4b e2 sub        sp, fp, #0x1c
00005378: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
0000537C: 20 30 9f e5 ldr        r3, [pc, #0x20] ; [0x000053A4]=0x00009FF4
00005380: 04 00 a0 e1 mov        r0, r4
00005384: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F380; relocated pointer -> plugin+0x000088C7
00005388: 91 04 00 eb bl         #0x65d4
0000538C: 14 30 9f e5 ldr        r3, [pc, #0x14] ; [0x000053A8]=0x00009FD0
00005390: 01 00 a0 e1 mov        r0, r1
00005394: 02 10 a0 e1 mov        r1, r2
00005398: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F370; relocated pointer -> plugin+0x000088C7
0000539C: 03 20 a0 e1 mov        r2, r3
000053A0: b3 06 00 eb bl         #0x6e74
000053A4: f4 9f 00 00 strdeq     sb, sl, [r0], -r4
000053A8: d0 9f 00 00 ldrdeq     sb, sl, [r0], -r0
000053AC: f0 4b 2d e9 push       {r4, r5, r6, r7, r8, sb, fp, lr}
000053B0: 18 b0 8d e2 add        fp, sp, #0x18
000053B4: 08 d0 4d e2 sub        sp, sp, #8
000053B8: 00 50 a0 e3 mov        r5, #0
000053BC: 80 00 51 e3 cmp        r1, #0x80
000053C0: 04 50 8d e5 str        r5, [sp, #4]
000053C4: 07 00 00 2a bhs        #0x53e8
000053C8: 04 10 cd e5 strb       r1, [sp, #4]
000053CC: 01 30 a0 e3 mov        r3, #1
000053D0: 00 90 a0 e3 mov        sb, #0
000053D4: 00 80 a0 e3 mov        r8, #0
000053D8: 04 20 90 e5 ldr        r2, [r0, #4]
000053DC: 00 00 52 e3 cmp        r2, #0
000053E0: 31 00 00 1a bne        #0x54ac
000053E4: 1f 00 00 ea b          #0x5468
000053E8: 7f 73 e0 e3 mvn        r7, #0xfc000001
000053EC: 01 30 a0 e1 mov        r3, r1
000053F0: 17 33 df e7 bfi        r3, r7, #6, #0x1a
000053F4: 21 23 a0 e1 lsr        r2, r1, #6
000053F8: 02 0b 51 e3 cmp        r1, #0x800
000053FC: 0a 00 00 2a bhs        #0x542c
00005400: 05 30 cd e5 strb       r3, [sp, #5]
00005404: c0 20 82 e3 orr        r2, r2, #0xc0
00005408: 04 20 cd e5 strb       r2, [sp, #4]
0000540C: 02 30 a0 e3 mov        r3, #2
00005410: 00 90 a0 e3 mov        sb, #0
00005414: 01 50 a0 e3 mov        r5, #1
00005418: 00 80 a0 e3 mov        r8, #0
0000541C: 04 20 90 e5 ldr        r2, [r0, #4]
00005420: 00 00 52 e3 cmp        r2, #0
00005424: 20 00 00 1a bne        #0x54ac
00005428: 0e 00 00 ea b          #0x5468
0000542C: 17 23 df e7 bfi        r2, r7, #6, #0x1a
00005430: 21 66 a0 e1 lsr        r6, r1, #0xc
00005434: 21 58 b0 e1 lsrs       r5, r1, #0x10
00005438: 0d 00 00 1a bne        #0x5474
0000543C: 06 30 cd e5 strb       r3, [sp, #6]
00005440: 03 30 a0 e3 mov        r3, #3
00005444: 05 20 cd e5 strb       r2, [sp, #5]
00005448: e0 20 86 e3 orr        r2, r6, #0xe0
0000544C: 04 20 cd e5 strb       r2, [sp, #4]
00005450: 01 90 a0 e3 mov        sb, #1
00005454: 00 50 a0 e3 mov        r5, #0
00005458: 00 80 a0 e3 mov        r8, #0
0000545C: 04 20 90 e5 ldr        r2, [r0, #4]
00005460: 00 00 52 e3 cmp        r2, #0
00005464: 10 00 00 1a bne        #0x54ac
00005468: 00 00 a0 e3 mov        r0, #0
0000546C: 18 d0 4b e2 sub        sp, fp, #0x18
00005470: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
00005474: 0f 50 e0 e3 mvn        r5, #0xf
00005478: 07 30 cd e5 strb       r3, [sp, #7]
0000547C: 21 59 85 e1 orr        r5, r5, r1, lsr #18
00005480: 04 50 cd e5 strb       r5, [sp, #4]
00005484: 04 30 a0 e3 mov        r3, #4
00005488: 01 80 a0 e3 mov        r8, #1
0000548C: 00 50 a0 e3 mov        r5, #0
00005490: 00 90 a0 e3 mov        sb, #0
00005494: 17 63 df e7 bfi        r6, r7, #6, #0x1a
00005498: 06 20 cd e5 strb       r2, [sp, #6]
0000549C: 05 60 cd e5 strb       r6, [sp, #5]
000054A0: 04 20 90 e5 ldr        r2, [r0, #4]
000054A4: 00 00 52 e3 cmp        r2, #0
000054A8: ee ff ff 0a beq        #0x5468
000054AC: 08 e0 90 e5 ldr        lr, [r0, #8]
000054B0: 01 40 42 e2 sub        r4, r2, #1
000054B4: 0e 70 54 e0 subs       r7, r4, lr
000054B8: 00 70 a0 33 movlo      r7, #0
000054BC: 03 00 57 e1 cmp        r7, r3
000054C0: 03 70 a0 21 movhs      r7, r3
000054C4: 0e c0 97 e0 adds       ip, r7, lr
000054C8: 34 00 00 2a bhs        #0x55a0
000054CC: 02 00 5c e1 cmp        ip, r2
000054D0: 32 00 00 8a bhi        #0x55a0
000054D4: 00 60 90 e5 ldr        r6, [r0]
000054D8: 0e 00 54 e1 cmp        r4, lr
000054DC: 27 00 00 9a bls        #0x5580
000054E0: 04 40 dd e5 ldrb       r4, [sp, #4]
000054E4: 0e 30 86 e0 add        r3, r6, lr
000054E8: 00 00 54 e3 cmp        r4, #0
000054EC: 3f 40 00 03 movweq     r4, #0x3f
000054F0: 01 00 57 e3 cmp        r7, #1
000054F4: 00 40 c3 e5 strb       r4, [r3]
000054F8: 20 00 00 0a beq        #0x5580
000054FC: 80 00 51 e3 cmp        r1, #0x80
00005500: 1e 00 00 3a blo        #0x5580
00005504: 05 10 dd e5 ldrb       r1, [sp, #5]
00005508: 00 00 51 e3 cmp        r1, #0
0000550C: 3f 10 00 03 movweq     r1, #0x3f
00005510: 01 10 c3 e5 strb       r1, [r3, #1]
00005514: 02 10 47 e2 sub        r1, r7, #2
00005518: 11 1f 6f e1 clz        r1, r1
0000551C: a1 12 a0 e1 lsr        r1, r1, #5
00005520: 05 10 91 e1 orrs       r1, r1, r5
00005524: 15 00 00 1a bne        #0x5580
00005528: 06 10 dd e5 ldrb       r1, [sp, #6]
0000552C: 00 00 51 e3 cmp        r1, #0
00005530: 3f 10 00 03 movweq     r1, #0x3f
00005534: 02 10 c3 e5 strb       r1, [r3, #2]
00005538: 03 10 47 e2 sub        r1, r7, #3
0000553C: 11 1f 6f e1 clz        r1, r1
00005540: a1 12 a0 e1 lsr        r1, r1, #5
00005544: 09 10 91 e1 orrs       r1, r1, sb
00005548: 0c 00 00 1a bne        #0x5580
0000554C: 07 10 dd e5 ldrb       r1, [sp, #7]
00005550: 00 00 51 e3 cmp        r1, #0
00005554: 3f 10 00 03 movweq     r1, #0x3f
00005558: 03 10 c3 e5 strb       r1, [r3, #3]
0000555C: 04 10 47 e2 sub        r1, r7, #4
00005560: 11 1f 6f e1 clz        r1, r1
00005564: a1 12 a0 e1 lsr        r1, r1, #5
00005568: 08 10 91 e1 orrs       r1, r1, r8
0000556C: 03 00 00 1a bne        #0x5580
00005570: 08 10 dd e5 ldrb       r1, [sp, #8]
00005574: 00 00 51 e3 cmp        r1, #0
00005578: 3f 10 00 03 movweq     r1, #0x3f
0000557C: 04 10 c3 e5 strb       r1, [r3, #4]
00005580: 02 00 5c e1 cmp        ip, r2
00005584: 08 c0 80 e5 str        ip, [r0, #8]
00005588: 09 00 00 2a bhs        #0x55b4
0000558C: 00 00 a0 e3 mov        r0, #0
00005590: 0c 00 c6 e7 strb       r0, [r6, ip]
00005594: 00 00 a0 e3 mov        r0, #0
00005598: 18 d0 4b e2 sub        sp, fp, #0x18
0000559C: f0 8b bd e8 pop        {r4, r5, r6, r7, r8, sb, fp, pc}
000055A0: 24 30 9f e5 ldr        r3, [pc, #0x24] ; [0x000055CC]=0x00009DCC
000055A4: 0e 00 a0 e1 mov        r0, lr
000055A8: 0c 10 a0 e1 mov        r1, ip
000055AC: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F380; relocated pointer -> plugin+0x000088C7
000055B0: 07 04 00 eb bl         #0x65d4
000055B4: 14 30 9f e5 ldr        r3, [pc, #0x14] ; [0x000055D0]=0x00009DA8
000055B8: 0c 00 a0 e1 mov        r0, ip
000055BC: 02 10 a0 e1 mov        r1, r2
000055C0: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F370; relocated pointer -> plugin+0x000088C7
000055C4: 03 20 a0 e1 mov        r2, r3
000055C8: 29 06 00 eb bl         #0x6e74
000055CC: cc 9d 00 00 andeq      sb, r0, ip, asr #27
000055D0: a8 9d 00 00 andeq      sb, r0, r8, lsr #27
000055D4: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
000055D8: 1c b0 8d e2 add        fp, sp, #0x1c
000055DC: 04 d0 4d e2 sub        sp, sp, #4
000055E0: 02 30 a0 e1 mov        r3, r2
000055E4: 01 20 a0 e1 mov        r2, r1
000055E8: 01 00 13 e3 tst        r3, #1
000055EC: 04 00 00 1a bne        #0x5604
000055F0: 50 11 9f e5 ldr        r1, [pc, #0x150] ; [0x00005748]=0x00009D94
000055F4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000F390
000055F8: 1c d0 4b e2 sub        sp, fp, #0x1c
000055FC: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005600: 40 03 00 ea b          #0x6308
00005604: 04 80 90 e5 ldr        r8, [r0, #4]
00005608: 00 00 58 e3 cmp        r8, #0
0000560C: 3e 00 00 0a beq        #0x570c
00005610: 08 e0 90 e5 ldr        lr, [r0, #8]
00005614: 01 10 48 e2 sub        r1, r8, #1
00005618: a3 90 a0 e1 lsr        sb, r3, #1
0000561C: 0e 40 51 e0 subs       r4, r1, lr
00005620: 09 a0 a0 e1 mov        sl, sb
00005624: 00 40 a0 33 movlo      r4, #0
00005628: 09 00 54 e1 cmp        r4, sb
0000562C: 04 a0 a0 31 movlo      sl, r4
00005630: 0e 10 9a e0 adds       r1, sl, lr
00005634: 37 00 00 2a bhs        #0x5718
00005638: 08 00 51 e1 cmp        r1, r8
0000563C: 35 00 00 8a bhi        #0x5718
00005640: 00 c0 90 e5 ldr        ip, [r0]
00005644: 00 00 5a e3 cmp        sl, #0
00005648: 2a 00 00 0a beq        #0x56f8
0000564C: 04 00 59 e1 cmp        sb, r4
00005650: 0e e0 8c e0 add        lr, ip, lr
00005654: 01 30 4a e2 sub        r3, sl, #1
00005658: 09 40 a0 31 movlo      r4, sb
0000565C: 03 00 54 e1 cmp        r4, r3
00005660: 0a 50 a0 e1 mov        r5, sl
00005664: 03 40 a0 21 movhs      r4, r3
00005668: 0e 30 a0 e1 mov        r3, lr
0000566C: 02 60 a0 e1 mov        r6, r2
00005670: 0f 00 54 e3 cmp        r4, #0xf
00005674: 13 00 00 9a bls        #0x56c8
00005678: 01 30 84 e2 add        r3, r4, #1
0000567C: 04 60 e0 e1 mvn        r6, r4
00005680: 0f 70 13 e2 ands       r7, r3, #0xf
00005684: 5f 0e c3 f2 vmov.i8    q8, #0x3f
00005688: 10 70 00 03 movweq     r7, #0x10
0000568C: 07 30 43 e0 sub        r3, r3, r7
00005690: 07 40 86 e0 add        r4, r6, r7
00005694: 03 60 82 e0 add        r6, r2, r3
00005698: 03 50 4a e0 sub        r5, sl, r3
0000569C: 03 30 8e e0 add        r3, lr, r3
000056A0: 00 c0 8d e5 str        ip, [sp]
000056A4: 0e 70 a0 e1 mov        r7, lr
000056A8: 02 c0 a0 e1 mov        ip, r2
000056AC: 0d 2a 6c f4 vld1.8     {d18, d19}, [ip]!
000056B0: 10 40 94 e2 adds       r4, r4, #0x10
000056B4: 62 41 f1 f3 vceq.i8    q10, q9, #0
000056B8: f4 21 60 f3 vbit       q9, q8, q10
000056BC: 0d 2a 47 f4 vst1.8     {d18, d19}, [r7]!
000056C0: f9 ff ff 1a bne        #0x56ac
000056C4: 00 c0 9d e5 ldr        ip, [sp]
000056C8: 09 40 82 e0 add        r4, r2, sb
000056CC: 0a 70 8e e0 add        r7, lr, sl
000056D0: 00 00 55 e3 cmp        r5, #0
000056D4: 04 00 56 11 cmpne      r6, r4
000056D8: 06 00 00 0a beq        #0x56f8
000056DC: 01 20 d6 e4 ldrb       r2, [r6], #1
000056E0: 01 50 45 e2 sub        r5, r5, #1
000056E4: 00 00 52 e3 cmp        r2, #0
000056E8: 3f 20 00 03 movweq     r2, #0x3f
000056EC: 01 20 c3 e4 strb       r2, [r3], #1
000056F0: 07 00 53 e1 cmp        r3, r7
000056F4: f5 ff ff 1a bne        #0x56d0
000056F8: 08 00 51 e1 cmp        r1, r8
000056FC: 08 10 80 e5 str        r1, [r0, #8]
00005700: 09 00 00 2a bhs        #0x572c
00005704: 00 00 a0 e3 mov        r0, #0
00005708: 01 00 cc e7 strb       r0, [ip, r1]
0000570C: 00 00 a0 e3 mov        r0, #0
00005710: 1c d0 4b e2 sub        sp, fp, #0x1c
00005714: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005718: 20 30 9f e5 ldr        r3, [pc, #0x20] ; [0x00005740]=0x00009C54
0000571C: 0e 00 a0 e1 mov        r0, lr
00005720: 08 20 a0 e1 mov        r2, r8
00005724: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F380; relocated pointer -> plugin+0x000088C7
00005728: a9 03 00 eb bl         #0x65d4
0000572C: 10 20 9f e5 ldr        r2, [pc, #0x10] ; [0x00005744]=0x00009C30
00005730: 01 00 a0 e1 mov        r0, r1
00005734: 08 10 a0 e1 mov        r1, r8
00005738: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000F370; relocated pointer -> plugin+0x000088C7
0000573C: cc 05 00 eb bl         #0x6e74
00005740: 54 9c 00 00 andeq      sb, r0, r4, asr ip
00005744: 30 9c 00 00 andeq      sb, r0, r0, lsr ip
00005748: 94 9d 00 00 muleq      r0, r4, sp

init:
0000574C: 00 48 2d e9 push       {fp, lr}
00005750: 0d b0 a0 e1 mov        fp, sp
00005754: 00 88 bd e8 pop        {fp, pc}
00005758: a0 48 2d e9 push       {r5, r7, fp, lr}
0000575C: 08 b0 8d e2 add        fp, sp, #8
00005760: 00 20 a0 e1 mov        r2, r0
00005764: 80 00 9f e5 ldr        r0, [pc, #0x80] ; [0x000057EC]=0x00011C5C
00005768: 01 70 a0 e1 mov        r7, r1
0000576C: 01 10 a0 e3 mov        r1, #1
00005770: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000173D4; BSS+0x000073D4
00005774: 9f 3e 90 e1 ldaex      r3, [r0]
00005778: 00 00 53 e3 cmp        r3, #0
0000577C: 0b 00 00 1a bne        #0x57b0
00005780: 91 5f 80 e1 strex      r5, r1, [r0]
00005784: 00 00 55 e3 cmp        r5, #0
00005788: f9 ff ff 1a bne        #0x5774
0000578C: 00 00 51 e3 cmp        r1, #0
00005790: 0a 00 00 0a beq        #0x57c0
00005794: 54 30 9f e5 ldr        r3, [pc, #0x54] ; [0x000057F0]=0x00009C20
00005798: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000F3C0
0000579C: 84 00 83 e8 stm        r3, {r2, r7}
000057A0: 02 20 a0 e3 mov        r2, #2
000057A4: 92 fc 80 e1 stl        r2, [r0]
000057A8: 01 00 21 e2 eor        r0, r1, #1
000057AC: a0 88 bd e8 pop        {r5, r7, fp, pc}
000057B0: 00 10 a0 e3 mov        r1, #0
000057B4: 1f f0 7f f5 clrex      
000057B8: 00 00 51 e3 cmp        r1, #0
000057BC: f4 ff ff 1a bne        #0x5794
000057C0: 01 00 53 e3 cmp        r3, #1
000057C4: 06 00 00 1a bne        #0x57e4
000057C8: 00 20 90 e5 ldr        r2, [r0]
000057CC: 01 00 52 e3 cmp        r2, #1
000057D0: 03 00 00 1a bne        #0x57e4
000057D4: 01 f0 20 e3 yield      
000057D8: 00 20 90 e5 ldr        r2, [r0]
000057DC: 01 00 52 e3 cmp        r2, #1
000057E0: fb ff ff 0a beq        #0x57d4
000057E4: 01 00 21 e2 eor        r0, r1, #1
000057E8: a0 88 bd e8 pop        {r5, r7, fp, pc}
000057EC: 5c 1c 01 00 andeq      r1, r1, ip, asr ip
000057F0: 20 9c 00 00 andeq      sb, r0, r0, lsr #24
000057F4: 00 48 2d e9 push       {fp, lr}
000057F8: 0d b0 a0 e1 mov        fp, sp
000057FC: 40 e0 9f e5 ldr        lr, [pc, #0x40] ; [0x00005844]=0x00009BB0
00005800: 40 00 9f e5 ldr        r0, [pc, #0x40] ; [0x00005848]=0x00011BC0
00005804: 40 30 9f e5 ldr        r3, [pc, #0x40] ; [0x0000584C]=0x000048B9
00005808: 0e e0 8f e0 add        lr, pc, lr ; plugin+0x0000F3C0
0000580C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x000173D4; BSS+0x000073D4
00005810: 38 c0 9f e5 ldr        ip, [pc, #0x38] ; [0x00005850]=0x00009B84
00005814: 9f 2c 90 e1 lda        r2, [r0]
00005818: 34 00 9f e5 ldr        r0, [pc, #0x34] ; [0x00005854]=0x00009B90
0000581C: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x0000F3A8
00005820: 03 30 8f e0 add        r3, pc, r3 ; plugin+0x0000A0E1; 'false00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464'
00005824: 02 00 52 e3 cmp        r2, #2
00005828: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F3C0]=0x00000001
0000582C: 04 20 9e e5 ldr        r2, [lr, #4]
00005830: 03 00 a0 11 movne      r0, r3
00005834: 0c 20 a0 11 movne      r2, ip
00005838: 10 20 92 e5 ldr        r2, [r2, #0x10]
0000583C: 00 48 bd e8 pop        {fp, lr}
00005840: 12 ff 2f e1 bx         r2
00005844: b0 9b 00 00 strheq     sb, [r0], -r0
00005848: c0 1b 01 00 andeq      r1, r1, r0, asr #23
0000584C: b9 48 00 00 strheq     r4, [r0], -sb
00005850: 84 9b 00 00 andeq      sb, r0, r4, lsl #23
00005854: 90 9b 00 00 muleq      r0, r0, fp
00005858: 00 48 2d e9 push       {fp, lr}
0000585C: 0d b0 a0 e1 mov        fp, sp
00005860: 00 88 bd e8 pop        {fp, pc}
00005864: 00 48 2d e9 push       {fp, lr}
00005868: 0d b0 a0 e1 mov        fp, sp
0000586C: 00 88 bd e8 pop        {fp, pc}
00005870: 00 48 2d e9 push       {fp, lr}
00005874: 0d b0 a0 e1 mov        fp, sp
00005878: 00 00 a0 e3 mov        r0, #0
0000587C: 00 88 bd e8 pop        {fp, pc}
00005880: 00 48 2d e9 push       {fp, lr}
00005884: 0d b0 a0 e1 mov        fp, sp
00005888: 10 d0 4d e2 sub        sp, sp, #0x10
0000588C: 00 30 d0 e5 ldrb       r3, [r0]
00005890: 98 c0 9f e5 ldr        ip, [pc, #0x98] ; [0x00005930]=0x00004846
00005894: 0a 00 53 e3 cmp        r3, #0xa
00005898: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x0000A0E6; '0001020304050607080910111213141516171819202122232425262728293031323334353637383940414243444546474849'
0000589C: 0c 00 00 3a blo        #0x58d4
000058A0: 29 00 a0 e3 mov        r0, #0x29
000058A4: 83 00 60 e1 smulbb     r0, r3, r0
000058A8: 20 26 a0 e1 lsr        r2, r0, #0xc
000058AC: 64 00 a0 e3 mov        r0, #0x64
000058B0: 92 30 60 e0 mls        r0, r2, r0, r3
000058B4: 70 00 ef e6 uxtb       r0, r0
000058B8: 80 00 8c e0 add        r0, ip, r0, lsl #1
000058BC: b0 00 d0 e1 ldrh       r0, [r0]
000058C0: b2 00 4b e1 strh       r0, [fp, #-2]
000058C4: 01 00 a0 e3 mov        r0, #1
000058C8: 00 00 53 e3 cmp        r3, #0
000058CC: 04 00 00 1a bne        #0x58e4
000058D0: 05 00 00 ea b          #0x58ec
000058D4: 03 00 a0 e3 mov        r0, #3
000058D8: 03 20 a0 e1 mov        r2, r3
000058DC: 00 00 53 e3 cmp        r3, #0
000058E0: 01 00 00 0a beq        #0x58ec
000058E4: 00 00 52 e3 cmp        r2, #0
000058E8: 05 00 00 0a beq        #0x5904
000058EC: 7f 20 02 e2 and        r2, r2, #0x7f
000058F0: 01 00 40 e2 sub        r0, r0, #1
000058F4: 03 30 4b e2 sub        r3, fp, #3
000058F8: 82 20 8c e0 add        r2, ip, r2, lsl #1
000058FC: 01 20 d2 e5 ldrb       r2, [r2, #1]
00005900: 00 20 c3 e7 strb       r2, [r3, r0]
00005904: 03 20 4b e2 sub        r2, fp, #3
00005908: 03 30 20 e2 eor        r3, r0, #3
0000590C: 00 20 82 e0 add        r2, r2, r0
00005910: 01 00 a0 e1 mov        r0, r1
00005914: f0 20 cd e1 strd       r2, r3, [sp]
00005918: 01 10 a0 e3 mov        r1, #1
0000591C: 01 20 a0 e3 mov        r2, #1
00005920: 00 30 a0 e3 mov        r3, #0
00005924: b2 00 00 eb bl         #0x5bf4
00005928: 0b d0 a0 e1 mov        sp, fp
0000592C: 00 88 bd e8 pop        {fp, pc}
00005930: 46 48 00 00 andeq      r4, r0, r6, asr #16
00005934: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005938: 1c b0 8d e2 add        fp, sp, #0x1c
0000593C: 1c d0 4d e2 sub        sp, sp, #0x1c
00005940: 00 50 90 e5 ldr        r5, [r0]
00005944: 01 60 a0 e1 mov        r6, r1
00005948: 3c 01 9f e5 ldr        r0, [pc, #0x13c] ; [0x00005A8C]=0x0000478A
0000594C: 0a 30 a0 e3 mov        r3, #0xa
00005950: fa 0f 55 e3 cmp        r5, #0x3e8
00005954: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000A0E6; '0001020304050607080910111213141516171819202122232425262728293031323334353637383940414243444546474849'
00005958: 05 10 a0 e1 mov        r1, r5
0000595C: 22 00 00 3a blo        #0x59ec
00005960: 7f 46 09 e3 movw       r4, #0x967f
00005964: 12 80 8d e2 add        r8, sp, #0x12
00005968: 00 30 a0 e3 mov        r3, #0
0000596C: 10 97 02 e3 movw       sb, #0x2710
00005970: 7b a4 01 e3 movw       sl, #0x147b
00005974: 64 e0 a0 e3 mov        lr, #0x64
00005978: 98 40 40 e3 movt       r4, #0x98 ; constant=0x0098967F
0000597C: 05 10 a0 e1 mov        r1, r5
00005980: 0c 60 8d e5 str        r6, [sp, #0xc]
00005984: 08 50 8d e5 str        r5, [sp, #8]
00005988: 01 20 a0 e1 mov        r2, r1
0000598C: 59 17 01 e3 movw       r1, #0x1759
00005990: b7 11 4d e3 movt       r1, #0xd1b7 ; constant=0xD1B71759
00005994: 03 70 88 e0 add        r7, r8, r3
00005998: 92 11 85 e0 umull      r1, r5, r2, r1
0000599C: 04 30 43 e2 sub        r3, r3, #4
000059A0: 04 00 52 e1 cmp        r2, r4
000059A4: a5 16 a0 e1 lsr        r1, r5, #0xd
000059A8: 91 29 65 e0 mls        r5, r1, sb, r2
000059AC: 75 c0 ff e6 uxth       ip, r5
000059B0: 2c 61 a0 e1 lsr        r6, ip, #2
000059B4: 86 0a 66 e1 smulbb     r6, r6, sl
000059B8: a6 68 a0 e1 lsr        r6, r6, #0x11
000059BC: 96 5e 65 e0 mls        r5, r6, lr, r5
000059C0: 86 60 80 e0 add        r6, r0, r6, lsl #1
000059C4: b0 60 d6 e1 ldrh       r6, [r6]
000059C8: b6 60 c7 e1 strh       r6, [r7, #6]
000059CC: 75 60 ff e6 uxth       r6, r5
000059D0: 86 60 80 e0 add        r6, r0, r6, lsl #1
000059D4: b0 60 d6 e1 ldrh       r6, [r6]
000059D8: b8 60 c7 e1 strh       r6, [r7, #8]
000059DC: e9 ff ff 8a bhi        #0x5988
000059E0: 0c 60 9d e5 ldr        r6, [sp, #0xc]
000059E4: 0a 30 83 e2 add        r3, r3, #0xa
000059E8: 08 50 9d e5 ldr        r5, [sp, #8]
000059EC: 09 00 51 e3 cmp        r1, #9
000059F0: 10 00 00 9a bls        #0x5a38
000059F4: 71 20 ff e6 uxth       r2, r1
000059F8: 7b 74 01 e3 movw       r7, #0x147b
000059FC: 22 21 a0 e1 lsr        r2, r2, #2
00005A00: 02 30 43 e2 sub        r3, r3, #2
00005A04: 82 07 62 e1 smulbb     r2, r2, r7
00005A08: 64 70 a0 e3 mov        r7, #0x64
00005A0C: a2 28 a0 e1 lsr        r2, r2, #0x11
00005A10: 92 17 61 e0 mls        r1, r2, r7, r1
00005A14: 12 70 8d e2 add        r7, sp, #0x12
00005A18: 03 70 87 e0 add        r7, r7, r3
00005A1C: 71 10 ff e6 uxth       r1, r1
00005A20: 81 10 80 e0 add        r1, r0, r1, lsl #1
00005A24: b0 10 d1 e1 ldrh       r1, [r1]
00005A28: b0 10 c7 e1 strh       r1, [r7]
00005A2C: 00 00 55 e3 cmp        r5, #0
00005A30: 03 00 00 1a bne        #0x5a44
00005A34: 04 00 00 ea b          #0x5a4c
00005A38: 01 20 a0 e1 mov        r2, r1
00005A3C: 00 00 55 e3 cmp        r5, #0
00005A40: 01 00 00 0a beq        #0x5a4c
00005A44: 00 00 52 e3 cmp        r2, #0
00005A48: 04 00 00 0a beq        #0x5a60
00005A4C: 82 00 80 e0 add        r0, r0, r2, lsl #1
00005A50: 01 30 43 e2 sub        r3, r3, #1
00005A54: 12 10 8d e2 add        r1, sp, #0x12
00005A58: 01 00 d0 e5 ldrb       r0, [r0, #1]
00005A5C: 03 00 c1 e7 strb       r0, [r1, r3]
00005A60: 12 00 8d e2 add        r0, sp, #0x12
00005A64: 0a 10 63 e2 rsb        r1, r3, #0xa
00005A68: 03 00 80 e0 add        r0, r0, r3
00005A6C: 01 20 a0 e3 mov        r2, #1
00005A70: f0 00 cd e1 strd       r0, r1, [sp]
00005A74: 06 00 a0 e1 mov        r0, r6
00005A78: 01 10 a0 e3 mov        r1, #1
00005A7C: 00 30 a0 e3 mov        r3, #0
00005A80: 5b 00 00 eb bl         #0x5bf4
00005A84: 1c d0 4b e2 sub        sp, fp, #0x1c
00005A88: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005A8C: 8a 47 00 00 andeq      r4, r0, sl, lsl #15
00005A90: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005A94: 1c b0 8d e2 add        fp, sp, #0x1c
00005A98: 1c d0 4d e2 sub        sp, sp, #0x1c
00005A9C: 00 50 90 e5 ldr        r5, [r0]
00005AA0: 01 60 a0 e1 mov        r6, r1
00005AA4: 44 11 9f e5 ldr        r1, [pc, #0x144] ; [0x00005BF0]=0x0000462A
00005AA8: 0a 30 a0 e3 mov        r3, #0xa
00005AAC: 00 00 55 e3 cmp        r5, #0
00005AB0: 05 20 a0 e1 mov        r2, r5
00005AB4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A0E6; '0001020304050607080910111213141516171819202122232425262728293031323334353637383940414243444546474849'
00005AB8: 00 20 62 42 rsbmi      r2, r2, #0
00005ABC: fa 0f 52 e3 cmp        r2, #0x3e8
00005AC0: 21 00 00 3a blo        #0x5b4c
00005AC4: 7f 46 09 e3 movw       r4, #0x967f
00005AC8: 12 80 8d e2 add        r8, sp, #0x12
00005ACC: 00 30 a0 e3 mov        r3, #0
00005AD0: 10 97 02 e3 movw       sb, #0x2710
00005AD4: 7b a4 01 e3 movw       sl, #0x147b
00005AD8: 64 e0 a0 e3 mov        lr, #0x64
00005ADC: 98 40 40 e3 movt       r4, #0x98 ; constant=0x0098967F
00005AE0: 08 50 8d e5 str        r5, [sp, #8]
00005AE4: 0c 60 8d e5 str        r6, [sp, #0xc]
00005AE8: 02 00 a0 e1 mov        r0, r2
00005AEC: 59 27 01 e3 movw       r2, #0x1759
00005AF0: b7 21 4d e3 movt       r2, #0xd1b7 ; constant=0xD1B71759
00005AF4: 03 70 88 e0 add        r7, r8, r3
00005AF8: 90 22 85 e0 umull      r2, r5, r0, r2
00005AFC: 04 30 43 e2 sub        r3, r3, #4
00005B00: 04 00 50 e1 cmp        r0, r4
00005B04: a5 26 a0 e1 lsr        r2, r5, #0xd
00005B08: 92 09 65 e0 mls        r5, r2, sb, r0
00005B0C: 75 c0 ff e6 uxth       ip, r5
00005B10: 2c 61 a0 e1 lsr        r6, ip, #2
00005B14: 86 0a 66 e1 smulbb     r6, r6, sl
00005B18: a6 68 a0 e1 lsr        r6, r6, #0x11
00005B1C: 96 5e 65 e0 mls        r5, r6, lr, r5
00005B20: 86 60 81 e0 add        r6, r1, r6, lsl #1
00005B24: b0 60 d6 e1 ldrh       r6, [r6]
00005B28: b6 60 c7 e1 strh       r6, [r7, #6]
00005B2C: 75 60 ff e6 uxth       r6, r5
00005B30: 86 60 81 e0 add        r6, r1, r6, lsl #1
00005B34: b0 60 d6 e1 ldrh       r6, [r6]
00005B38: b8 60 c7 e1 strh       r6, [r7, #8]
00005B3C: e9 ff ff 8a bhi        #0x5ae8
00005B40: 0c 60 9d e5 ldr        r6, [sp, #0xc]
00005B44: 0a 30 83 e2 add        r3, r3, #0xa
00005B48: 08 50 9d e5 ldr        r5, [sp, #8]
00005B4C: 09 00 52 e3 cmp        r2, #9
00005B50: 10 00 00 9a bls        #0x5b98
00005B54: 72 00 ff e6 uxth       r0, r2
00005B58: 7b 74 01 e3 movw       r7, #0x147b
00005B5C: 20 01 a0 e1 lsr        r0, r0, #2
00005B60: 02 30 43 e2 sub        r3, r3, #2
00005B64: 80 07 60 e1 smulbb     r0, r0, r7
00005B68: 64 70 a0 e3 mov        r7, #0x64
00005B6C: a0 08 a0 e1 lsr        r0, r0, #0x11
00005B70: 90 27 62 e0 mls        r2, r0, r7, r2
00005B74: 12 70 8d e2 add        r7, sp, #0x12
00005B78: 03 70 87 e0 add        r7, r7, r3
00005B7C: 72 20 ff e6 uxth       r2, r2
00005B80: 82 20 81 e0 add        r2, r1, r2, lsl #1
00005B84: b0 20 d2 e1 ldrh       r2, [r2]
00005B88: b0 20 c7 e1 strh       r2, [r7]
00005B8C: 00 00 55 e3 cmp        r5, #0
00005B90: 03 00 00 1a bne        #0x5ba4
00005B94: 04 00 00 ea b          #0x5bac
00005B98: 02 00 a0 e1 mov        r0, r2
00005B9C: 00 00 55 e3 cmp        r5, #0
00005BA0: 01 00 00 0a beq        #0x5bac
00005BA4: 00 00 50 e3 cmp        r0, #0
00005BA8: 04 00 00 0a beq        #0x5bc0
00005BAC: 80 00 81 e0 add        r0, r1, r0, lsl #1
00005BB0: 01 30 43 e2 sub        r3, r3, #1
00005BB4: 12 10 8d e2 add        r1, sp, #0x12
00005BB8: 01 00 d0 e5 ldrb       r0, [r0, #1]
00005BBC: 03 00 c1 e7 strb       r0, [r1, r3]
00005BC0: 12 00 8d e2 add        r0, sp, #0x12
00005BC4: 0a 10 63 e2 rsb        r1, r3, #0xa
00005BC8: 03 00 80 e0 add        r0, r0, r3
00005BCC: 01 20 a0 e3 mov        r2, #1
00005BD0: f0 00 cd e1 strd       r0, r1, [sp]
00005BD4: 05 00 e0 e1 mvn        r0, r5
00005BD8: a0 1f a0 e1 lsr        r1, r0, #0x1f
00005BDC: 06 00 a0 e1 mov        r0, r6
00005BE0: 00 30 a0 e3 mov        r3, #0
00005BE4: 02 00 00 eb bl         #0x5bf4
00005BE8: 1c d0 4b e2 sub        sp, fp, #0x1c
00005BEC: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005BF0: 2a 46 00 00 andeq      r4, r0, sl, lsr #12
00005BF4: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005BF8: 1c b0 8d e2 add        fp, sp, #0x1c
00005BFC: 1c d0 4d e2 sub        sp, sp, #0x1c
00005C00: 0c a0 9b e5 ldr        sl, [fp, #0xc]
00005C04: 03 90 a0 e1 mov        sb, r3
00005C08: 02 c0 a0 e1 mov        ip, r2
00005C0C: 00 00 51 e3 cmp        r1, #0
00005C10: 15 00 00 0a beq        #0x5c6c
00005C14: 08 60 90 e5 ldr        r6, [r0, #8]
00005C18: 2b 20 a0 e3 mov        r2, #0x2b
00005C1C: 02 16 16 e2 ands       r1, r6, #0x200000
00005C20: 00 20 e0 03 mvneq      r2, #0
00005C24: a1 7a 8a e0 add        r7, sl, r1, lsr #21
00005C28: 08 50 9b e5 ldr        r5, [fp, #8]
00005C2C: 02 05 16 e3 tst        r6, #0x800000
00005C30: 18 50 8d e5 str        r5, [sp, #0x18]
00005C34: 13 00 00 0a beq        #0x5c88
00005C38: 10 00 59 e3 cmp        sb, #0x10
00005C3C: 26 00 00 2a bhs        #0x5cdc
00005C40: 00 10 a0 e3 mov        r1, #0
00005C44: 00 00 59 e3 cmp        sb, #0
00005C48: 2d 00 00 0a beq        #0x5d04
00005C4C: 0c 50 a0 e1 mov        r5, ip
00005C50: 09 30 a0 e1 mov        r3, sb
00005C54: d1 40 d5 e0 ldrsb      r4, [r5], #1
00005C58: 41 00 74 e3 cmn        r4, #0x41
00005C5C: 01 10 81 c2 addgt      r1, r1, #1
00005C60: 01 30 53 e2 subs       r3, r3, #1
00005C64: fa ff ff 1a bne        #0x5c54
00005C68: 25 00 00 ea b          #0x5d04
00005C6C: 08 60 90 e5 ldr        r6, [r0, #8]
00005C70: 01 70 8a e2 add        r7, sl, #1
00005C74: 2d 20 a0 e3 mov        r2, #0x2d
00005C78: 08 50 9b e5 ldr        r5, [fp, #8]
00005C7C: 02 05 16 e3 tst        r6, #0x800000
00005C80: 18 50 8d e5 str        r5, [sp, #0x18]
00005C84: eb ff ff 1a bne        #0x5c38
00005C88: 00 c0 a0 e3 mov        ip, #0
00005C8C: bc 80 d0 e1 ldrh       r8, [r0, #0xc]
00005C90: 08 00 57 e1 cmp        r7, r8
00005C94: 1f 00 00 3a blo        #0x5d18
00005C98: 90 00 90 e8 ldm        r0, {r4, r7}
00005C9C: 07 10 a0 e1 mov        r1, r7
00005CA0: 0c 30 a0 e1 mov        r3, ip
00005CA4: 00 90 8d e5 str        sb, [sp]
00005CA8: 04 00 a0 e1 mov        r0, r4
00005CAC: fe 01 00 eb bl         #0x64ac
00005CB0: 00 10 a0 e1 mov        r1, r0
00005CB4: 01 00 a0 e3 mov        r0, #1
00005CB8: 00 00 51 e3 cmp        r1, #0
00005CBC: 96 00 00 1a bne        #0x5f1c
00005CC0: 0c 30 97 e5 ldr        r3, [r7, #0xc]
00005CC4: 04 00 a0 e1 mov        r0, r4
00005CC8: 05 10 a0 e1 mov        r1, r5
00005CCC: 0a 20 a0 e1 mov        r2, sl
00005CD0: 1c d0 4b e2 sub        sp, fp, #0x1c
00005CD4: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005CD8: 13 ff 2f e1 bx         r3
00005CDC: 00 80 a0 e1 mov        r8, r0
00005CE0: 0c 00 a0 e1 mov        r0, ip
00005CE4: 09 10 a0 e1 mov        r1, sb
00005CE8: 0c 50 a0 e1 mov        r5, ip
00005CEC: 02 40 a0 e1 mov        r4, r2
00005CF0: 72 02 00 eb bl         #0x66c0
00005CF4: 00 10 a0 e1 mov        r1, r0
00005CF8: 04 20 a0 e1 mov        r2, r4
00005CFC: 05 c0 a0 e1 mov        ip, r5
00005D00: 08 00 a0 e1 mov        r0, r8
00005D04: 18 50 9d e5 ldr        r5, [sp, #0x18]
00005D08: 07 70 81 e0 add        r7, r1, r7
00005D0C: bc 80 d0 e1 ldrh       r8, [r0, #0xc]
00005D10: 08 00 57 e1 cmp        r7, r8
00005D14: df ff ff 2a bhs        #0x5c98
00005D18: 01 04 16 e3 tst        r6, #0x1000000
00005D1C: 14 a0 8d e5 str        sl, [sp, #0x14]
00005D20: 0e 00 00 1a bne        #0x5d60
00005D24: d6 1e e1 e7 ubfx       r1, r6, #0x1d, #2
00005D28: 10 20 8d e5 str        r2, [sp, #0x10]
00005D2C: 0c c0 8d e5 str        ip, [sp, #0xc]
00005D30: 10 20 8f e2 add        r2, pc, #0x10 ; plugin+0x00005D48
00005D34: 07 30 48 e0 sub        r3, r8, r7
00005D38: 9f 6a df e7 bfc        r6, #0x15, #0xb
00005D3C: 01 11 92 e7 ldr        r1, [r2, r1, lsl #2]
00005D40: 00 80 a0 e3 mov        r8, #0
00005D44: 01 f0 82 e0 add        pc, r2, r1
00005D48: f4 00 00 00 strdeq     r0, r1, [r0], -r4
00005D4C: 10 00 00 00 andeq      r0, r0, r0, lsl r0
00005D50: ec 00 00 00 andeq      r0, r0, ip, ror #1
00005D54: 10 00 00 00 andeq      r0, r0, r0, lsl r0
00005D58: 03 80 a0 e1 mov        r8, r3
00005D5C: 36 00 00 ea b          #0x5e3c
00005D60: 08 50 80 e2 add        r5, r0, #8
00005D64: 00 10 00 e3 movw       r1, #0
00005D68: e0 1f 49 e3 movt       r1, #0x9fe0 ; constant=0x9FE00000
00005D6C: 10 04 90 e8 ldm        r0, {r4, sl}
00005D70: 00 60 95 e5 ldr        r6, [r5]
00005D74: 04 30 95 e5 ldr        r3, [r5, #4]
00005D78: 01 10 06 e0 and        r1, r6, r1
00005D7C: 10 30 8d e5 str        r3, [sp, #0x10]
00005D80: 30 10 81 e3 orr        r1, r1, #0x30
00005D84: 0c 30 a0 e1 mov        r3, ip
00005D88: 02 12 81 e3 orr        r1, r1, #0x20000000
00005D8C: 08 10 80 e5 str        r1, [r0, #8]
00005D90: 04 00 a0 e1 mov        r0, r4
00005D94: 0a 10 a0 e1 mov        r1, sl
00005D98: 00 90 8d e5 str        sb, [sp]
00005D9C: c2 01 00 eb bl         #0x64ac
00005DA0: 00 10 a0 e1 mov        r1, r0
00005DA4: 01 00 a0 e3 mov        r0, #1
00005DA8: 00 00 51 e3 cmp        r1, #0
00005DAC: 5a 00 00 1a bne        #0x5f1c
00005DB0: 06 90 a0 e1 mov        sb, r6
00005DB4: 77 00 ff e6 uxth       r0, r7
00005DB8: 00 00 58 e1 cmp        r8, r0
00005DBC: 0c 50 8d e5 str        r5, [sp, #0xc]
00005DC0: 0c 00 00 0a beq        #0x5df8
00005DC4: 07 00 48 e0 sub        r0, r8, r7
00005DC8: 10 50 9a e5 ldr        r5, [sl, #0x10]
00005DCC: 00 70 a0 e3 mov        r7, #0
00005DD0: 70 60 ff e6 uxth       r6, r0
00005DD4: 04 00 a0 e1 mov        r0, r4
00005DD8: 30 10 a0 e3 mov        r1, #0x30
00005DDC: 35 ff 2f e1 blx        r5
00005DE0: 00 00 50 e3 cmp        r0, #0
00005DE4: 4e 00 00 1a bne        #0x5f24
00005DE8: 01 70 87 e2 add        r7, r7, #1
00005DEC: 77 00 ff e6 uxth       r0, r7
00005DF0: 06 00 50 e1 cmp        r0, r6
00005DF4: f6 ff ff 3a blo        #0x5dd4
00005DF8: 18 10 9d e5 ldr        r1, [sp, #0x18]
00005DFC: 04 00 a0 e1 mov        r0, r4
00005E00: 14 20 9d e5 ldr        r2, [sp, #0x14]
00005E04: 0c 30 9a e5 ldr        r3, [sl, #0xc]
00005E08: 33 ff 2f e1 blx        r3
00005E0C: 00 00 50 e3 cmp        r0, #0
00005E10: 01 00 a0 e3 mov        r0, #1
00005E14: 40 00 00 1a bne        #0x5f1c
00005E18: 0c 00 9d e5 ldr        r0, [sp, #0xc]
00005E1C: 10 10 9d e5 ldr        r1, [sp, #0x10]
00005E20: 00 90 80 e5 str        sb, [r0]
00005E24: 04 10 80 e5 str        r1, [r0, #4]
00005E28: 00 00 a0 e3 mov        r0, #0
00005E2C: 1c d0 4b e2 sub        sp, fp, #0x1c
00005E30: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005E34: 73 10 ff e6 uxth       r1, r3
00005E38: a1 80 a0 e1 lsr        r8, r1, #1
00005E3C: 00 70 90 e5 ldr        r7, [r0]
00005E40: 04 50 90 e5 ldr        r5, [r0, #4]
00005E44: ff 0f 0f e3 movw       r0, #0xffff
00005E48: 00 00 18 e1 tst        r8, r0
00005E4C: 08 30 8d e5 str        r3, [sp, #8]
00005E50: 0b 00 00 0a beq        #0x5e84
00005E54: 10 40 95 e5 ldr        r4, [r5, #0x10]
00005E58: 00 a0 a0 e3 mov        sl, #0
00005E5C: 07 00 a0 e1 mov        r0, r7
00005E60: 06 10 a0 e1 mov        r1, r6
00005E64: 34 ff 2f e1 blx        r4
00005E68: 00 00 50 e3 cmp        r0, #0
00005E6C: 2c 00 00 1a bne        #0x5f24
00005E70: 01 a0 8a e2 add        sl, sl, #1
00005E74: 78 00 ff e6 uxth       r0, r8
00005E78: 7a 10 ff e6 uxth       r1, sl
00005E7C: 00 00 51 e1 cmp        r1, r0
00005E80: f5 ff ff 3a blo        #0x5e5c
00005E84: 00 90 8d e5 str        sb, [sp]
00005E88: 07 00 a0 e1 mov        r0, r7
00005E8C: 10 20 9d e5 ldr        r2, [sp, #0x10]
00005E90: 05 10 a0 e1 mov        r1, r5
00005E94: 0c 30 9d e5 ldr        r3, [sp, #0xc]
00005E98: 83 01 00 eb bl         #0x64ac
00005E9C: 00 10 a0 e1 mov        r1, r0
00005EA0: 01 00 a0 e3 mov        r0, #1
00005EA4: 00 00 51 e3 cmp        r1, #0
00005EA8: 1b 00 00 1a bne        #0x5f1c
00005EAC: 18 10 9d e5 ldr        r1, [sp, #0x18]
00005EB0: 07 00 a0 e1 mov        r0, r7
00005EB4: 14 20 9d e5 ldr        r2, [sp, #0x14]
00005EB8: 0c 30 95 e5 ldr        r3, [r5, #0xc]
00005EBC: 33 ff 2f e1 blx        r3
00005EC0: 08 30 9d e5 ldr        r3, [sp, #8]
00005EC4: 00 10 a0 e1 mov        r1, r0
00005EC8: 01 00 a0 e3 mov        r0, #1
00005ECC: 00 00 51 e3 cmp        r1, #0
00005ED0: 11 00 00 1a bne        #0x5f1c
00005ED4: 00 00 a0 e3 mov        r0, #0
00005ED8: 78 10 ff e6 uxth       r1, r8
00005EDC: 73 20 ff e6 uxth       r2, r3
00005EE0: 01 00 52 e1 cmp        r2, r1
00005EE4: 0c 00 00 0a beq        #0x5f1c
00005EE8: 08 00 43 e0 sub        r0, r3, r8
00005EEC: 10 80 95 e5 ldr        r8, [r5, #0x10]
00005EF0: 00 50 a0 e3 mov        r5, #0
00005EF4: 70 40 ff e6 uxth       r4, r0
00005EF8: 07 00 a0 e1 mov        r0, r7
00005EFC: 06 10 a0 e1 mov        r1, r6
00005F00: 38 ff 2f e1 blx        r8
00005F04: 00 00 50 e3 cmp        r0, #0
00005F08: 03 00 00 1a bne        #0x5f1c
00005F0C: 01 50 85 e2 add        r5, r5, #1
00005F10: 75 10 ff e6 uxth       r1, r5
00005F14: 04 00 51 e1 cmp        r1, r4
00005F18: f6 ff ff 3a blo        #0x5ef8
00005F1C: 1c d0 4b e2 sub        sp, fp, #0x1c
00005F20: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005F24: 01 00 a0 e3 mov        r0, #1
00005F28: 1c d0 4b e2 sub        sp, fp, #0x1c
00005F2C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005F30: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00005F34: 1c b0 8d e2 add        fp, sp, #0x1c
00005F38: 24 d0 4d e2 sub        sp, sp, #0x24
00005F3C: d0 40 c0 e1 ldrd       r4, r5, [r0]
00005F40: 00 70 a0 e1 mov        r7, r0
00005F44: 0c a0 95 e5 ldr        sl, [r5, #0xc]
00005F48: 03 90 a0 e1 mov        sb, r3
00005F4C: 02 60 a0 e1 mov        r6, r2
00005F50: 04 00 a0 e1 mov        r0, r4
00005F54: 3a ff 2f e1 blx        sl
00005F58: 01 80 a0 e3 mov        r8, #1
00005F5C: 00 00 50 e3 cmp        r0, #0
00005F60: 02 00 00 0a beq        #0x5f70
00005F64: 08 00 a0 e1 mov        r0, r8
00005F68: 1c d0 4b e2 sub        sp, fp, #0x1c
00005F6C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00005F70: 0a 00 d7 e5 ldrb       r0, [r7, #0xa]
00005F74: 80 00 10 e3 tst        r0, #0x80
00005F78: 0e 00 00 1a bne        #0x5fb8
00005F7C: 28 11 9f e5 ldr        r1, [pc, #0x128] ; [0x000060AC]=0x00004323
00005F80: 04 00 a0 e1 mov        r0, r4
00005F84: 01 20 a0 e3 mov        r2, #1
00005F88: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A2B3
00005F8C: 3a ff 2f e1 blx        sl
00005F90: 00 00 50 e3 cmp        r0, #0
00005F94: f2 ff ff 1a bne        #0x5f64
00005F98: 08 00 9b e5 ldr        r0, [fp, #8]
00005F9C: 07 10 a0 e1 mov        r1, r7
00005FA0: 0c 20 90 e5 ldr        r2, [r0, #0xc]
00005FA4: 09 00 a0 e1 mov        r0, sb
00005FA8: 32 ff 2f e1 blx        r2
00005FAC: 00 00 50 e3 cmp        r0, #0
00005FB0: eb ff ff 1a bne        #0x5f64
00005FB4: 24 00 00 ea b          #0x604c
00005FB8: f0 10 9f e5 ldr        r1, [pc, #0xf0] ; [0x000060B0]=0x000042E8
00005FBC: 04 00 a0 e1 mov        r0, r4
00005FC0: 02 20 a0 e3 mov        r2, #2
00005FC4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A2B4
00005FC8: 3a ff 2f e1 blx        sl
00005FCC: 00 00 50 e3 cmp        r0, #0
00005FD0: e3 ff ff 1a bne        #0x5f64
00005FD4: d8 00 9f e5 ldr        r0, [pc, #0xd8] ; [0x000060B4]=0x000093DC
00005FD8: 13 10 8d e2 add        r1, sp, #0x13
00005FDC: 0c 10 8d e5 str        r1, [sp, #0xc]
00005FE0: 08 10 87 e2 add        r1, r7, #8
00005FE4: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x0000F3C8
00005FE8: 18 00 8d e5 str        r0, [sp, #0x18]
00005FEC: 08 00 9b e5 ldr        r0, [fp, #8]
00005FF0: d0 20 c1 e1 ldrd       r2, r3, [r1]
00005FF4: 14 10 8d e2 add        r1, sp, #0x14
00005FF8: 08 50 8d e5 str        r5, [sp, #8]
00005FFC: 0c 50 90 e5 ldr        r5, [r0, #0xc]
00006000: 04 00 8d e2 add        r0, sp, #4
00006004: 14 00 8d e5 str        r0, [sp, #0x14]
00006008: 09 00 a0 e1 mov        r0, sb
0000600C: 13 80 cd e5 strb       r8, [sp, #0x13]
00006010: 04 40 8d e5 str        r4, [sp, #4]
00006014: 20 30 8d e5 str        r3, [sp, #0x20]
00006018: 1c 20 8d e5 str        r2, [sp, #0x1c]
0000601C: 35 ff 2f e1 blx        r5
00006020: 00 00 50 e3 cmp        r0, #0
00006024: ce ff ff 1a bne        #0x5f64
00006028: 18 10 9d e5 ldr        r1, [sp, #0x18]
0000602C: 02 20 a0 e3 mov        r2, #2
00006030: 14 00 9d e5 ldr        r0, [sp, #0x14]
00006034: 0c 30 91 e5 ldr        r3, [r1, #0xc]
00006038: 78 10 9f e5 ldr        r1, [pc, #0x78] ; [0x000060B8]=0x0000426C
0000603C: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A2B0
00006040: 33 ff 2f e1 blx        r3
00006044: 00 00 50 e3 cmp        r0, #0
00006048: c5 ff ff 1a bne        #0x5f64
0000604C: 00 00 56 e3 cmp        r6, #0
00006050: 0b 00 00 1a bne        #0x6084
00006054: 08 00 87 e2 add        r0, r7, #8
00006058: 02 00 d0 e5 ldrb       r0, [r0, #2]
0000605C: 80 00 10 e3 tst        r0, #0x80
00006060: 07 00 00 1a bne        #0x6084
00006064: d0 00 c7 e1 ldrd       r0, r1, [r7]
00006068: 01 20 a0 e3 mov        r2, #1
0000606C: 0c 30 91 e5 ldr        r3, [r1, #0xc]
00006070: 48 10 9f e5 ldr        r1, [pc, #0x48] ; [0x000060C0]=0x0000423A
00006074: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A2B6
00006078: 33 ff 2f e1 blx        r3
0000607C: 00 00 50 e3 cmp        r0, #0
00006080: b7 ff ff 1a bne        #0x5f64
00006084: d0 00 c7 e1 ldrd       r0, r1, [r7]
00006088: 01 20 a0 e3 mov        r2, #1
0000608C: 0c 30 91 e5 ldr        r3, [r1, #0xc]
00006090: 24 10 9f e5 ldr        r1, [pc, #0x24] ; [0x000060BC]=0x00004216
00006094: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A2B2
00006098: 33 ff 2f e1 blx        r3
0000609C: 00 80 a0 e1 mov        r8, r0
000060A0: 08 00 a0 e1 mov        r0, r8
000060A4: 1c d0 4b e2 sub        sp, fp, #0x1c
000060A8: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000060AC: 23 43 00 00 andeq      r4, r0, r3, lsr #6
000060B0: e8 42 00 00 andeq      r4, r0, r8, ror #5
000060B4: dc 93 00 00 ldrdeq     sb, sl, [r0], -ip
000060B8: 6c 42 00 00 andeq      r4, r0, ip, ror #4
000060BC: 16 42 00 00 andeq      r4, r0, r6, lsl r2
000060C0: 3a 42 00 00 andeq      r4, r0, sl, lsr r2
000060C4: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
000060C8: 1c b0 8d e2 add        fp, sp, #0x1c
000060CC: 0c d0 4d e2 sub        sp, sp, #0xc
000060D0: 08 40 90 e5 ldr        r4, [r0, #8]
000060D4: 06 03 14 e3 tst        r4, #0x18000000
000060D8: 85 00 00 0a beq        #0x62f4
000060DC: 01 02 14 e3 tst        r4, #0x10000000
000060E0: 08 10 8d e5 str        r1, [sp, #8]
000060E4: 0b 00 00 1a bne        #0x6118
000060E8: 10 00 52 e3 cmp        r2, #0x10
000060EC: 26 00 00 2a bhs        #0x618c
000060F0: 00 00 52 e3 cmp        r2, #0
000060F4: 77 00 00 0a beq        #0x62d8
000060F8: 00 30 a0 e3 mov        r3, #0
000060FC: 02 60 a0 e1 mov        r6, r2
00006100: d1 70 d1 e0 ldrsb      r7, [r1], #1
00006104: 41 00 77 e3 cmn        r7, #0x41
00006108: 01 30 83 c2 addgt      r3, r3, #1
0000610C: 01 20 52 e2 subs       r2, r2, #1
00006110: fa ff ff 1a bne        #0x6100
00006114: 2a 00 00 ea b          #0x61c4
00006118: be c0 d0 e1 ldrh       ip, [r0, #0xe]
0000611C: 00 00 5c e3 cmp        ip, #0
00006120: 24 00 00 0a beq        #0x61b8
00006124: 02 e0 81 e0 add        lr, r1, r2
00006128: 00 60 a0 e3 mov        r6, #0
0000612C: 01 30 a0 e1 mov        r3, r1
00006130: 0c 20 a0 e1 mov        r2, ip
00006134: 08 00 00 ea b          #0x615c
00006138: ef 00 53 e3 cmp        r3, #0xef
0000613C: 03 30 a0 e3 mov        r3, #3
00006140: 04 30 00 83 movwhi     r3, #4
00006144: 03 30 85 e0 add        r3, r5, r3
00006148: 05 50 43 e0 sub        r5, r3, r5
0000614C: 01 20 52 e2 subs       r2, r2, #1
00006150: 06 60 85 e0 add        r6, r5, r6
00006154: 07 40 a0 e1 mov        r4, r7
00006158: 17 00 00 0a beq        #0x61bc
0000615C: 0e 00 53 e1 cmp        r3, lr
00006160: 16 00 00 0a beq        #0x61c0
00006164: 03 50 a0 e1 mov        r5, r3
00006168: 04 70 a0 e1 mov        r7, r4
0000616C: d1 40 d3 e0 ldrsb      r4, [r3], #1
00006170: 01 00 74 e3 cmn        r4, #1
00006174: f3 ff ff ca bgt        #0x6148
00006178: 74 30 ef e6 uxtb       r3, r4
0000617C: e0 00 53 e3 cmp        r3, #0xe0
00006180: ec ff ff 2a bhs        #0x6138
00006184: 02 30 85 e2 add        r3, r5, #2
00006188: ee ff ff ea b          #0x6148
0000618C: 00 50 a0 e1 mov        r5, r0
00006190: 01 00 a0 e1 mov        r0, r1
00006194: 02 10 a0 e1 mov        r1, r2
00006198: 02 60 a0 e1 mov        r6, r2
0000619C: 47 01 00 eb bl         #0x66c0
000061A0: 00 30 a0 e1 mov        r3, r0
000061A4: 05 00 a0 e1 mov        r0, r5
000061A8: bc 10 d0 e1 ldrh       r1, [r0, #0xc]
000061AC: 01 00 53 e1 cmp        r3, r1
000061B0: 06 00 00 3a blo        #0x61d0
000061B4: 4c 00 00 ea b          #0x62ec
000061B8: 00 60 a0 e3 mov        r6, #0
000061BC: 00 20 a0 e3 mov        r2, #0
000061C0: 02 30 4c e0 sub        r3, ip, r2
000061C4: bc 10 d0 e1 ldrh       r1, [r0, #0xc]
000061C8: 01 00 53 e1 cmp        r3, r1
000061CC: 46 00 00 2a bhs        #0x62ec
000061D0: 03 30 41 e0 sub        r3, r1, r3
000061D4: d4 1e e1 e7 ubfx       r1, r4, #0x1d, #2
000061D8: 0c 20 8f e2 add        r2, pc, #0xc ; plugin+0x000061EC
000061DC: 9f 4a df e7 bfc        r4, #0x15, #0xb
000061E0: 00 70 a0 e3 mov        r7, #0
000061E4: 01 11 92 e7 ldr        r1, [r2, r1, lsl #2]
000061E8: 01 f0 82 e0 add        pc, r2, r1
000061EC: 20 00 00 00 andeq      r0, r0, r0, lsr #32
000061F0: 10 00 00 00 andeq      r0, r0, r0, lsl r0
000061F4: 18 00 00 00 andeq      r0, r0, r8, lsl r0
000061F8: 20 00 00 00 andeq      r0, r0, r0, lsr #32
000061FC: 03 70 a0 e1 mov        r7, r3
00006200: 01 00 00 ea b          #0x620c
00006204: 73 10 ff e6 uxth       r1, r3
00006208: a1 70 a0 e1 lsr        r7, r1, #1
0000620C: 00 80 90 e5 ldr        r8, [r0]
00006210: 04 50 90 e5 ldr        r5, [r0, #4]
00006214: ff 0f 0f e3 movw       r0, #0xffff
00006218: 00 00 17 e1 tst        r7, r0
0000621C: 04 30 8d e5 str        r3, [sp, #4]
00006220: 0b 00 00 0a beq        #0x6254
00006224: 10 90 95 e5 ldr        sb, [r5, #0x10]
00006228: 00 a0 a0 e3 mov        sl, #0
0000622C: 08 00 a0 e1 mov        r0, r8
00006230: 04 10 a0 e1 mov        r1, r4
00006234: 39 ff 2f e1 blx        sb
00006238: 00 00 50 e3 cmp        r0, #0
0000623C: 22 00 00 1a bne        #0x62cc
00006240: 01 a0 8a e2 add        sl, sl, #1
00006244: 77 00 ff e6 uxth       r0, r7
00006248: 7a 10 ff e6 uxth       r1, sl
0000624C: 00 00 51 e1 cmp        r1, r0
00006250: f5 ff ff 3a blo        #0x622c
00006254: 08 10 9d e5 ldr        r1, [sp, #8]
00006258: 08 00 a0 e1 mov        r0, r8
0000625C: 0c 30 95 e5 ldr        r3, [r5, #0xc]
00006260: 06 20 a0 e1 mov        r2, r6
00006264: 33 ff 2f e1 blx        r3
00006268: 04 30 9d e5 ldr        r3, [sp, #4]
0000626C: 00 10 a0 e1 mov        r1, r0
00006270: 01 00 a0 e3 mov        r0, #1
00006274: 00 00 51 e3 cmp        r1, #0
00006278: 11 00 00 1a bne        #0x62c4
0000627C: 00 00 a0 e3 mov        r0, #0
00006280: 77 10 ff e6 uxth       r1, r7
00006284: 73 20 ff e6 uxth       r2, r3
00006288: 01 00 52 e1 cmp        r2, r1
0000628C: 0c 00 00 0a beq        #0x62c4
00006290: 07 00 43 e0 sub        r0, r3, r7
00006294: 10 50 95 e5 ldr        r5, [r5, #0x10]
00006298: 00 60 a0 e3 mov        r6, #0
0000629C: 70 70 ff e6 uxth       r7, r0
000062A0: 08 00 a0 e1 mov        r0, r8
000062A4: 04 10 a0 e1 mov        r1, r4
000062A8: 35 ff 2f e1 blx        r5
000062AC: 00 00 50 e3 cmp        r0, #0
000062B0: 03 00 00 1a bne        #0x62c4
000062B4: 01 60 86 e2 add        r6, r6, #1
000062B8: 76 10 ff e6 uxth       r1, r6
000062BC: 07 00 51 e1 cmp        r1, r7
000062C0: f6 ff ff 3a blo        #0x62a0
000062C4: 1c d0 4b e2 sub        sp, fp, #0x1c
000062C8: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000062CC: 01 00 a0 e3 mov        r0, #1
000062D0: 1c d0 4b e2 sub        sp, fp, #0x1c
000062D4: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000062D8: 02 60 a0 e1 mov        r6, r2
000062DC: 00 30 a0 e3 mov        r3, #0
000062E0: bc 10 d0 e1 ldrh       r1, [r0, #0xc]
000062E4: 01 00 53 e1 cmp        r3, r1
000062E8: b8 ff ff 3a blo        #0x61d0
000062EC: 08 10 9d e5 ldr        r1, [sp, #8]
000062F0: 06 20 a0 e1 mov        r2, r6
000062F4: 09 00 90 e8 ldm        r0, {r0, r3}
000062F8: 0c 30 93 e5 ldr        r3, [r3, #0xc]
000062FC: 1c d0 4b e2 sub        sp, fp, #0x1c
00006300: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00006304: 13 ff 2f e1 bx         r3
00006308: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
0000630C: 1c b0 8d e2 add        fp, sp, #0x1c
00006310: 14 d0 4d e2 sub        sp, sp, #0x14
00006314: 03 40 a0 e1 mov        r4, r3
00006318: 01 90 a0 e1 mov        sb, r1
0000631C: 00 50 a0 e1 mov        r5, r0
00006320: 01 00 13 e3 tst        r3, #1
00006324: 52 00 00 1a bne        #0x6474
00006328: 00 60 d2 e5 ldrb       r6, [r2]
0000632C: 00 00 56 e3 cmp        r6, #0
00006330: 57 00 00 0a beq        #0x6494
00006334: 0c a0 99 e5 ldr        sl, [sb, #0xc]
00006338: 04 00 8d e2 add        r0, sp, #4
0000633C: 00 80 a0 e3 mov        r8, #0
00006340: 08 00 80 e2 add        r0, r0, #8
00006344: 00 00 8d e5 str        r0, [sp]
00006348: 23 00 00 ea b          #0x63dc
0000634C: 20 00 00 e3 movw       r0, #0x20
00006350: 01 00 16 e3 tst        r6, #1
00006354: 00 00 46 e3 movt       r0, #0x6000 ; constant=0x60000020
00006358: 05 70 82 12 addne      r7, r2, #5
0000635C: 01 00 92 15 ldrne      r0, [r2, #1]
00006360: 02 00 16 e3 tst        r6, #2
00006364: b2 20 d7 10 ldrhne     r2, [r7], #2
00006368: 00 10 a0 e3 mov        r1, #0
0000636C: 00 20 a0 03 moveq      r2, #0
00006370: 04 00 16 e3 tst        r6, #4
00006374: b2 10 d7 10 ldrhne     r1, [r7], #2
00006378: 08 00 16 e3 tst        r6, #8
0000637C: b2 80 d7 10 ldrhne     r8, [r7], #2
00006380: 10 00 16 e3 tst        r6, #0x10
00006384: 82 21 84 10 addne      r2, r4, r2, lsl #3
00006388: 0c 00 8d e5 str        r0, [sp, #0xc]
0000638C: 08 90 8d e5 str        sb, [sp, #8]
00006390: b4 20 d2 11 ldrhne     r2, [r2, #4]
00006394: 20 00 16 e3 tst        r6, #0x20
00006398: 81 11 84 10 addne      r1, r4, r1, lsl #3
0000639C: b0 21 cd e1 strh       r2, [sp, #0x10]
000063A0: 04 50 8d e5 str        r5, [sp, #4]
000063A4: b4 10 d1 11 ldrhne     r1, [r1, #4]
000063A8: b2 11 cd e1 strh       r1, [sp, #0x12]
000063AC: 04 10 a0 e1 mov        r1, r4
000063B0: 88 01 b1 e7 ldr        r0, [r1, r8, lsl #3]!
000063B4: 04 20 91 e5 ldr        r2, [r1, #4]
000063B8: 04 10 8d e2 add        r1, sp, #4
000063BC: 32 ff 2f e1 blx        r2
000063C0: 00 00 50 e3 cmp        r0, #0
000063C4: 35 00 00 1a bne        #0x64a0
000063C8: 01 80 88 e2 add        r8, r8, #1
000063CC: 07 20 a0 e1 mov        r2, r7
000063D0: 00 60 d2 e5 ldrb       r6, [r2]
000063D4: 00 00 56 e3 cmp        r6, #0
000063D8: 2d 00 00 0a beq        #0x6494
000063DC: 01 70 82 e2 add        r7, r2, #1
000063E0: 76 00 af e6 sxtb       r0, r6
000063E4: 01 00 70 e3 cmn        r0, #1
000063E8: 0a 00 00 da ble        #0x6418
000063EC: 05 00 a0 e1 mov        r0, r5
000063F0: 07 10 a0 e1 mov        r1, r7
000063F4: 06 20 a0 e1 mov        r2, r6
000063F8: 3a ff 2f e1 blx        sl
000063FC: 00 00 50 e3 cmp        r0, #0
00006400: 26 00 00 1a bne        #0x64a0
00006404: 06 20 87 e0 add        r2, r7, r6
00006408: 00 60 d2 e5 ldrb       r6, [r2]
0000640C: 00 00 56 e3 cmp        r6, #0
00006410: f1 ff ff 1a bne        #0x63dc
00006414: 1e 00 00 ea b          #0x6494
00006418: 80 00 56 e3 cmp        r6, #0x80
0000641C: 11 00 00 0a beq        #0x6468
00006420: c0 00 56 e3 cmp        r6, #0xc0
00006424: c8 ff ff 1a bne        #0x634c
00006428: 00 00 9d e5 ldr        r0, [sp]
0000642C: 20 20 00 e3 movw       r2, #0x20
00006430: 00 20 46 e3 movt       r2, #0x6000 ; constant=0x60000020
00006434: 00 10 a0 e3 mov        r1, #0
00006438: 08 90 8d e5 str        sb, [sp, #8]
0000643C: 00 20 80 e5 str        r2, [r0]
00006440: 04 10 80 e5 str        r1, [r0, #4]
00006444: 04 10 a0 e1 mov        r1, r4
00006448: 88 01 b1 e7 ldr        r0, [r1, r8, lsl #3]!
0000644C: 04 50 8d e5 str        r5, [sp, #4]
00006450: 04 20 91 e5 ldr        r2, [r1, #4]
00006454: 04 10 8d e2 add        r1, sp, #4
00006458: 32 ff 2f e1 blx        r2
0000645C: 00 00 50 e3 cmp        r0, #0
00006460: d8 ff ff 0a beq        #0x63c8
00006464: 0d 00 00 ea b          #0x64a0
00006468: b1 60 d2 e1 ldrh       r6, [r2, #1]
0000646C: 03 70 82 e2 add        r7, r2, #3
00006470: dd ff ff ea b          #0x63ec
00006474: a4 30 a0 e1 lsr        r3, r4, #1
00006478: 02 10 a0 e1 mov        r1, r2
0000647C: 0c c0 99 e5 ldr        ip, [sb, #0xc]
00006480: 05 00 a0 e1 mov        r0, r5
00006484: 03 20 a0 e1 mov        r2, r3
00006488: 1c d0 4b e2 sub        sp, fp, #0x1c
0000648C: f0 4f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00006490: 1c ff 2f e1 bx         ip
00006494: 00 00 a0 e3 mov        r0, #0
00006498: 1c d0 4b e2 sub        sp, fp, #0x1c
0000649C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000064A0: 01 00 a0 e3 mov        r0, #1
000064A4: 1c d0 4b e2 sub        sp, fp, #0x1c
000064A8: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000064AC: f0 48 2d e9 push       {r4, r5, r6, r7, fp, lr}
000064B0: 10 b0 8d e2 add        fp, sp, #0x10
000064B4: 08 50 9b e5 ldr        r5, [fp, #8]
000064B8: 03 40 a0 e1 mov        r4, r3
000064BC: 01 70 a0 e1 mov        r7, r1
000064C0: 00 60 a0 e1 mov        r6, r0
000064C4: 01 00 72 e3 cmn        r2, #1
000064C8: 07 00 00 0a beq        #0x64ec
000064CC: 10 30 97 e5 ldr        r3, [r7, #0x10]
000064D0: 06 00 a0 e1 mov        r0, r6
000064D4: 02 10 a0 e1 mov        r1, r2
000064D8: 33 ff 2f e1 blx        r3
000064DC: 00 10 a0 e1 mov        r1, r0
000064E0: 01 00 a0 e3 mov        r0, #1
000064E4: 00 00 51 e3 cmp        r1, #0
000064E8: 08 00 00 1a bne        #0x6510
000064EC: 00 00 54 e3 cmp        r4, #0
000064F0: 05 00 00 0a beq        #0x650c
000064F4: 0c 30 97 e5 ldr        r3, [r7, #0xc]
000064F8: 06 00 a0 e1 mov        r0, r6
000064FC: 04 10 a0 e1 mov        r1, r4
00006500: 05 20 a0 e1 mov        r2, r5
00006504: f0 48 bd e8 pop        {r4, r5, r6, r7, fp, lr}
00006508: 13 ff 2f e1 bx         r3
0000650C: 00 00 a0 e3 mov        r0, #0
00006510: f0 88 bd e8 pop        {r4, r5, r6, r7, fp, pc}
00006514: 00 48 2d e9 push       {fp, lr}
00006518: 0d b0 a0 e1 mov        fp, sp
0000651C: 09 00 90 e8 ldm        r0, {r0, r3}
00006520: 0c 20 93 e5 ldr        r2, [r3, #0xc]
00006524: 00 48 bd e8 pop        {fp, lr}
00006528: 12 ff 2f e1 bx         r2
0000652C: 00 48 2d e9 push       {fp, lr}
00006530: 0d b0 a0 e1 mov        fp, sp
00006534: d0 20 c0 e1 ldrd       r2, r3, [r0]
00006538: 01 00 a0 e1 mov        r0, r1
0000653C: 02 10 a0 e1 mov        r1, r2
00006540: 03 20 a0 e1 mov        r2, r3
00006544: 00 48 bd e8 pop        {fp, lr}
00006548: dd fe ff ea b          #0x60c4
0000654C: 00 48 2d e9 push       {fp, lr}
00006550: 0d b0 a0 e1 mov        fp, sp
00006554: d0 20 c0 e1 ldrd       r2, r3, [r0]
00006558: d0 00 c1 e1 ldrd       r0, r1, [r1]
0000655C: 00 48 bd e8 pop        {fp, lr}
00006560: 68 ff ff ea b          #0x6308
00006564: 00 48 2d e9 push       {fp, lr}
00006568: 0d b0 a0 e1 mov        fp, sp
0000656C: 00 00 d0 e5 ldrb       r0, [r0]
00006570: 01 20 a0 e1 mov        r2, r1
00006574: 00 00 50 e3 cmp        r0, #0
00006578: 05 00 00 0a beq        #0x6594
0000657C: 2c 10 9f e5 ldr        r1, [pc, #0x2c] ; [0x000065B0]=0x00002EA7
00006580: 02 00 a0 e1 mov        r0, r2
00006584: 04 20 a0 e3 mov        r2, #4
00006588: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009437; 'true(..)    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not yet deter'
0000658C: 00 48 bd e8 pop        {fp, lr}
00006590: cb fe ff ea b          #0x60c4
00006594: 10 10 9f e5 ldr        r1, [pc, #0x10] ; [0x000065AC]=0x00003B39
00006598: 02 00 a0 e1 mov        r0, r2
0000659C: 05 20 a0 e3 mov        r2, #5
000065A0: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000A0E1; 'false00010203040506070809101112131415161718192021222324252627282930313233343536373839404142434445464'
000065A4: 00 48 bd e8 pop        {fp, lr}
000065A8: c5 fe ff ea b          #0x60c4
000065AC: 39 3b 00 00 andeq      r3, r0, sb, lsr fp
000065B0: a7 2e 00 00 andeq      r2, r0, r7, lsr #29
000065B4: 00 48 2d e9 push       {fp, lr}
000065B8: 0d b0 a0 e1 mov        fp, sp
000065BC: 01 30 a0 e1 mov        r3, r1
000065C0: 00 10 a0 e1 mov        r1, r0
000065C4: 02 00 a0 e1 mov        r0, r2
000065C8: 03 20 a0 e1 mov        r2, r3
000065CC: 00 48 bd e8 pop        {fp, lr}
000065D0: bb fe ff ea b          #0x60c4
000065D4: 00 48 2d e9 push       {fp, lr}
000065D8: 0d b0 a0 e1 mov        fp, sp
000065DC: 18 d0 4d e2 sub        sp, sp, #0x18
000065E0: 02 00 50 e1 cmp        r0, r2
000065E4: 0e 00 00 9a bls        #0x6624
000065E8: c0 c0 9f e5 ldr        ip, [pc, #0xc0] ; [0x000066B0]=0x00002601
000065EC: 04 10 8d e2 add        r1, sp, #4
000065F0: 05 00 8d e8 stm        sp, {r0, r2}
000065F4: 03 20 a0 e1 mov        r2, r3
000065F8: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x00008C01
000065FC: b0 00 9f e5 ldr        r0, [pc, #0xb0] ; [0x000066B4]=0x00008E58
00006600: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F460]=0x00005934; relocated pointer -> plugin+0x00005934
00006604: 10 10 8d e5 str        r1, [sp, #0x10]
00006608: 08 10 8d e2 add        r1, sp, #8
0000660C: 14 00 8d e5 str        r0, [sp, #0x14]
00006610: 0c 00 8d e5 str        r0, [sp, #0xc]
00006614: 0d 00 a0 e1 mov        r0, sp
00006618: 08 00 8d e5 str        r0, [sp, #8]
0000661C: 0c 00 a0 e1 mov        r0, ip
00006620: 24 02 00 eb bl         #0x6eb8
00006624: 02 00 51 e1 cmp        r1, r2
00006628: 10 00 00 8a bhi        #0x6670
0000662C: 01 00 50 e1 cmp        r0, r1
00006630: 0e 00 00 9a bls        #0x6670
00006634: 6c 20 9f e5 ldr        r2, [pc, #0x6c] ; [0x000066A8]=0x00002591
00006638: 03 00 8d e8 stm        sp, {r0, r1}
0000663C: 04 10 8d e2 add        r1, sp, #4
00006640: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x00008BD9
00006644: 60 00 9f e5 ldr        r0, [pc, #0x60] ; [0x000066AC]=0x00008E10
00006648: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F460]=0x00005934; relocated pointer -> plugin+0x00005934
0000664C: 10 10 8d e5 str        r1, [sp, #0x10]
00006650: 08 10 8d e2 add        r1, sp, #8
00006654: 14 00 8d e5 str        r0, [sp, #0x14]
00006658: 0c 00 8d e5 str        r0, [sp, #0xc]
0000665C: 0d 00 a0 e1 mov        r0, sp
00006660: 08 00 8d e5 str        r0, [sp, #8]
00006664: 02 00 a0 e1 mov        r0, r2
00006668: 03 20 a0 e1 mov        r2, r3
0000666C: 11 02 00 eb bl         #0x6eb8
00006670: 40 00 9f e5 ldr        r0, [pc, #0x40] ; [0x000066B8]=0x0000251E
00006674: 06 00 8d e8 stm        sp, {r1, r2}
00006678: 04 20 8d e2 add        r2, sp, #4
0000667C: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00008BA2
00006680: 34 10 9f e5 ldr        r1, [pc, #0x34] ; [0x000066BC]=0x00008DD4
00006684: 01 10 9f e7 ldr        r1, [pc, r1] ; [0x0000F460]=0x00005934; relocated pointer -> plugin+0x00005934
00006688: 14 10 8d e5 str        r1, [sp, #0x14]
0000668C: 0c 10 8d e5 str        r1, [sp, #0xc]
00006690: 0d 10 a0 e1 mov        r1, sp
00006694: 08 10 8d e5 str        r1, [sp, #8]
00006698: 08 10 8d e2 add        r1, sp, #8
0000669C: 10 20 8d e5 str        r2, [sp, #0x10]
000066A0: 03 20 a0 e1 mov        r2, r3
000066A4: 03 02 00 eb bl         #0x6eb8
000066A8: 91 25 00 00 muleq      r0, r1, r5
000066AC: 10 8e 00 00 andeq      r8, r0, r0, lsl lr
000066B0: 01 26 00 00 andeq      r2, r0, r1, lsl #12
000066B4: 58 8e 00 00 andeq      r8, r0, r8, asr lr
000066B8: 1e 25 00 00 andeq      r2, r0, lr, lsl r5
000066BC: d4 8d 00 00 ldrdeq     r8, sb, [r0], -r4
000066C0: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
000066C4: 1c b0 8d e2 add        fp, sp, #0x1c
000066C8: 04 d0 4d e2 sub        sp, sp, #4
000066CC: 00 70 a0 e1 mov        r7, r0
000066D0: 03 00 80 e2 add        r0, r0, #3
000066D4: 03 20 c0 e3 bic        r2, r0, #3
000066D8: 07 50 42 e0 sub        r5, r2, r7
000066DC: 05 00 51 e1 cmp        r1, r5
000066E0: 25 00 00 2a bhs        #0x677c
000066E4: 00 00 51 e3 cmp        r1, #0
000066E8: cd 00 00 0a beq        #0x6a24
000066EC: 00 60 a0 e3 mov        r6, #0
000066F0: 00 00 a0 e3 mov        r0, #0
000066F4: 04 00 51 e3 cmp        r1, #4
000066F8: 16 00 00 3a blo        #0x6758
000066FC: 03 60 c1 e3 bic        r6, r1, #3
00006700: 50 00 c0 f2 vmov.i32   q8, #0
00006704: 30 28 c4 f2 vmvn.i16   d18, #0x40
00006708: 0d 00 a0 e1 mov        r0, sp
0000670C: 51 40 c0 f2 vmov.i32   q10, #1
00006710: 07 20 a0 e1 mov        r2, r7
00006714: 06 30 a0 e1 mov        r3, r6
00006718: 04 50 92 e4 ldr        r5, [r2], #4
0000671C: 04 30 53 e2 subs       r3, r3, #4
00006720: 00 50 8d e5 str        r5, [sp]
00006724: 3f 38 e0 f4 vld1.32    {d19[0]}, [r0:0x20]
00006728: 33 6a c8 f2 vmovl.s8   q11, d19
0000672C: a2 33 56 f2 vcgt.s16   d19, d22, d18
00006730: 33 6a d0 f3 vmovl.u16  q11, d19
00006734: f4 61 46 f2 vand       q11, q11, q10
00006738: e6 08 60 f2 vadd.i32   q8, q8, q11
0000673C: f5 ff ff 1a bne        #0x6718
00006740: a1 08 60 f2 vadd.i32   d16, d16, d17
00006744: 06 00 51 e1 cmp        r1, r6
00006748: 90 0b 30 ee vmov.32    r0, d16[1]
0000674C: 90 2b 10 ee vmov.32    r2, d16[0]
00006750: 00 00 82 e0 add        r0, r2, r0
00006754: 06 00 00 0a beq        #0x6774
00006758: 06 20 87 e0 add        r2, r7, r6
0000675C: 06 10 41 e0 sub        r1, r1, r6
00006760: d1 30 d2 e0 ldrsb      r3, [r2], #1
00006764: 41 00 73 e3 cmn        r3, #0x41
00006768: 01 00 80 c2 addgt      r0, r0, #1
0000676C: 01 10 51 e2 subs       r1, r1, #1
00006770: fa ff ff 1a bne        #0x6760
00006774: 1c d0 4b e2 sub        sp, fp, #0x1c
00006778: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
0000677C: 05 30 41 e0 sub        r3, r1, r5
00006780: 23 a1 b0 e1 lsrs       sl, r3, #2
00006784: d6 ff ff 0a beq        #0x66e4
00006788: 03 c0 03 e2 and        ip, r3, #3
0000678C: 00 00 a0 e3 mov        r0, #0
00006790: 00 10 a0 e3 mov        r1, #0
00006794: 07 00 52 e1 cmp        r2, r7
00006798: 06 00 00 0a beq        #0x67b8
0000679C: 02 20 47 e0 sub        r2, r7, r2
000067A0: 07 40 a0 e1 mov        r4, r7
000067A4: d1 60 d4 e0 ldrsb      r6, [r4], #1
000067A8: 41 00 76 e3 cmn        r6, #0x41
000067AC: 01 10 81 c2 addgt      r1, r1, #1
000067B0: 01 20 92 e2 adds       r2, r2, #1
000067B4: fa ff ff 3a blo        #0x67a4
000067B8: 05 50 87 e0 add        r5, r7, r5
000067BC: 00 00 5c e3 cmp        ip, #0
000067C0: 0f 00 00 0a beq        #0x6804
000067C4: 0e 01 c3 e3 bic        r0, r3, #0x80000003
000067C8: 00 20 85 e0 add        r2, r5, r0
000067CC: 00 00 a0 e3 mov        r0, #0
000067D0: d0 70 d2 e1 ldrsb      r7, [r2]
000067D4: 41 00 77 e3 cmn        r7, #0x41
000067D8: 01 00 00 c3 movwgt     r0, #1
000067DC: 01 00 5c e3 cmp        ip, #1
000067E0: 07 00 00 0a beq        #0x6804
000067E4: d1 70 d2 e1 ldrsb      r7, [r2, #1]
000067E8: 41 00 77 e3 cmn        r7, #0x41
000067EC: 01 00 80 c2 addgt      r0, r0, #1
000067F0: 02 00 5c e3 cmp        ip, #2
000067F4: 02 00 00 0a beq        #0x6804
000067F8: d2 20 d2 e1 ldrsb      r2, [r2, #2]
000067FC: 41 00 72 e3 cmn        r2, #0x41
00006800: 01 00 80 c2 addgt      r0, r0, #1
00006804: 51 0e c0 f2 vmov.i8    q8, #1
00006808: 01 91 00 e3 movw       sb, #0x101
0000680C: 01 00 80 e0 add        r0, r0, r1
00006810: 01 91 40 e3 movt       sb, #0x101 ; constant=0x01010101
00006814: 0d 00 00 ea b          #0x6850
00006818: 00 80 a0 e3 mov        r8, #0
0000681C: ff 20 00 e3 movw       r2, #0xff
00006820: 0e a0 4a e0 sub        sl, sl, lr
00006824: ff 20 40 e3 movt       r2, #0xff ; constant=0x00FF00FF
00006828: 02 10 08 e0 and        r1, r8, r2
0000682C: 28 24 02 e0 and        r2, r2, r8, lsr #8
00006830: 0e 51 8c e0 add        r5, ip, lr, lsl #2
00006834: 01 10 82 e0 add        r1, r2, r1
00006838: 01 20 00 e3 movw       r2, #1
0000683C: 01 20 40 e3 movt       r2, #1 ; constant=0x00010001
00006840: 03 40 1e e2 ands       r4, lr, #3
00006844: 91 02 01 e0 mul        r1, r1, r2
00006848: 21 08 80 e0 add        r0, r0, r1, lsr #16
0000684C: 53 00 00 1a bne        #0x69a0
00006850: 00 00 5a e3 cmp        sl, #0
00006854: c6 ff ff 0a beq        #0x6774
00006858: c0 00 5a e3 cmp        sl, #0xc0
0000685C: 0a e0 a0 e1 mov        lr, sl
00006860: c0 e0 a0 23 movhs      lr, #0xc0
00006864: 05 c0 a0 e1 mov        ip, r5
00006868: 3f 1e a0 e3 mov        r1, #0x3f0
0000686C: 0e 51 11 e0 ands       r5, r1, lr, lsl #2
00006870: e8 ff ff 0a beq        #0x6818
00006874: 0e 21 a0 e1 lsl        r2, lr, #2
00006878: 00 80 a0 e3 mov        r8, #0
0000687C: 10 20 42 e2 sub        r2, r2, #0x10
00006880: 0c 70 a0 e1 mov        r7, ip
00006884: 30 00 52 e3 cmp        r2, #0x30
00006888: 28 00 00 3a blo        #0x6930
0000688C: 01 10 a0 e3 mov        r1, #1
00006890: 50 20 c0 f2 vmov.i32   q9, #0
00006894: 22 12 81 e0 add        r1, r1, r2, lsr #4
00006898: 0c 20 a0 e1 mov        r2, ip
0000689C: 03 30 c1 e3 bic        r3, r1, #3
000068A0: 03 72 8c e0 add        r7, ip, r3, lsl #4
000068A4: 03 40 a0 e1 mov        r4, r3
000068A8: 8d 41 62 f4 vld4.32    {d20, d22, d24, d26}, [r2]!
000068AC: 04 40 54 e2 subs       r4, r4, #4
000068B0: 8d 51 62 f4 vld4.32    {d21, d23, d25, d27}, [r2]!
000068B4: e4 c5 f0 f3 vmvn       q14, q10
000068B8: e6 e5 f0 f3 vmvn       q15, q11
000068BC: 74 00 ba f3 vshr.u32   q0, q10, #6
000068C0: 7c c0 f9 f3 vshr.u32   q14, q14, #7
000068C4: e8 25 b0 f3 vmvn       q1, q12
000068C8: d0 c1 6c f2 vorr       q14, q14, q0
000068CC: 76 40 ba f3 vshr.u32   q2, q11, #6
000068D0: 7e e0 f9 f3 vshr.u32   q15, q15, #7
000068D4: ea 05 b0 f3 vmvn       q0, q13
000068D8: f0 c1 4c f2 vand       q14, q14, q8
000068DC: 78 60 ba f3 vshr.u32   q3, q12, #6
000068E0: 52 20 b9 f3 vshr.u32   q1, q1, #7
000068E4: d4 e1 6e f2 vorr       q15, q15, q2
000068E8: 7a 40 fa f3 vshr.u32   q10, q13, #6
000068EC: 50 60 f9 f3 vshr.u32   q11, q0, #7
000068F0: 56 81 62 f2 vorr       q12, q1, q3
000068F4: f0 a1 4e f2 vand       q13, q15, q8
000068F8: e2 28 6c f2 vadd.i32   q9, q14, q9
000068FC: f4 41 66 f2 vorr       q10, q11, q10
00006900: f0 61 48 f2 vand       q11, q12, q8
00006904: ea 28 62 f2 vadd.i32   q9, q9, q13
00006908: f0 41 44 f2 vand       q10, q10, q8
0000690C: e6 28 62 f2 vadd.i32   q9, q9, q11
00006910: e4 28 62 f2 vadd.i32   q9, q9, q10
00006914: e3 ff ff 1a bne        #0x68a8
00006918: a3 28 62 f2 vadd.i32   d18, d18, d19
0000691C: 03 00 51 e1 cmp        r1, r3
00006920: 90 2b 32 ee vmov.32    r2, d18[1]
00006924: 90 4b 12 ee vmov.32    r4, d18[0]
00006928: 02 80 84 e0 add        r8, r4, r2
0000692C: ba ff ff 0a beq        #0x681c
00006930: 05 20 8c e0 add        r2, ip, r5
00006934: 30 00 97 e8 ldm        r7, {r4, r5}
00006938: 05 10 e0 e1 mvn        r1, r5
0000693C: a1 13 a0 e1 lsr        r1, r1, #7
00006940: 25 13 81 e1 orr        r1, r1, r5, lsr #6
00006944: 08 30 97 e5 ldr        r3, [r7, #8]
00006948: 04 50 e0 e1 mvn        r5, r4
0000694C: 09 10 01 e0 and        r1, r1, sb
00006950: a5 53 a0 e1 lsr        r5, r5, #7
00006954: 24 43 85 e1 orr        r4, r5, r4, lsr #6
00006958: 09 40 04 e0 and        r4, r4, sb
0000695C: 0c 60 97 e5 ldr        r6, [r7, #0xc]
00006960: 08 40 84 e0 add        r4, r4, r8
00006964: 10 70 87 e2 add        r7, r7, #0x10
00006968: 01 10 84 e0 add        r1, r4, r1
0000696C: 03 40 e0 e1 mvn        r4, r3
00006970: a4 43 a0 e1 lsr        r4, r4, #7
00006974: 23 33 84 e1 orr        r3, r4, r3, lsr #6
00006978: 09 30 03 e0 and        r3, r3, sb
0000697C: 02 00 57 e1 cmp        r7, r2
00006980: 03 10 81 e0 add        r1, r1, r3
00006984: 06 30 e0 e1 mvn        r3, r6
00006988: a3 33 a0 e1 lsr        r3, r3, #7
0000698C: 26 33 83 e1 orr        r3, r3, r6, lsr #6
00006990: 09 30 03 e0 and        r3, r3, sb
00006994: 03 80 81 e0 add        r8, r1, r3
00006998: e5 ff ff 1a bne        #0x6934
0000699C: 9e ff ff ea b          #0x681c
000069A0: fc 10 0e e2 and        r1, lr, #0xfc
000069A4: 01 00 54 e3 cmp        r4, #1
000069A8: 01 11 bc e7 ldr        r1, [ip, r1, lsl #2]!
000069AC: 01 20 e0 e1 mvn        r2, r1
000069B0: a2 23 a0 e1 lsr        r2, r2, #7
000069B4: 21 13 82 e1 orr        r1, r2, r1, lsr #6
000069B8: 09 20 01 e0 and        r2, r1, sb
000069BC: 0d 00 00 0a beq        #0x69f8
000069C0: 04 10 9c e5 ldr        r1, [ip, #4]
000069C4: 02 00 54 e3 cmp        r4, #2
000069C8: 01 30 e0 e1 mvn        r3, r1
000069CC: a3 33 a0 e1 lsr        r3, r3, #7
000069D0: 21 13 83 e1 orr        r1, r3, r1, lsr #6
000069D4: 09 10 01 e0 and        r1, r1, sb
000069D8: 02 20 81 e0 add        r2, r1, r2
000069DC: 05 00 00 0a beq        #0x69f8
000069E0: 08 10 9c e5 ldr        r1, [ip, #8]
000069E4: 01 30 e0 e1 mvn        r3, r1
000069E8: a3 33 a0 e1 lsr        r3, r3, #7
000069EC: 21 13 83 e1 orr        r1, r3, r1, lsr #6
000069F0: 09 10 01 e0 and        r1, r1, sb
000069F4: 02 20 81 e0 add        r2, r1, r2
000069F8: ff 30 00 e3 movw       r3, #0xff
000069FC: ff 30 40 e3 movt       r3, #0xff ; constant=0x00FF00FF
00006A00: 03 10 02 e0 and        r1, r2, r3
00006A04: 22 24 03 e0 and        r2, r3, r2, lsr #8
00006A08: 01 10 82 e0 add        r1, r2, r1
00006A0C: 01 20 00 e3 movw       r2, #1
00006A10: 01 20 40 e3 movt       r2, #1 ; constant=0x00010001
00006A14: 91 02 01 e0 mul        r1, r1, r2
00006A18: 21 08 80 e0 add        r0, r0, r1, lsr #16
00006A1C: 1c d0 4b e2 sub        sp, fp, #0x1c
00006A20: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00006A24: 00 00 a0 e3 mov        r0, #0
00006A28: 1c d0 4b e2 sub        sp, fp, #0x1c
00006A2C: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00006A30: 10 4c 2d e9 push       {r4, sl, fp, lr}
00006A34: 08 b0 8d e2 add        fp, sp, #8
00006A38: 10 d0 4d e2 sub        sp, sp, #0x10
00006A3C: 01 c0 a0 e1 mov        ip, r1
00006A40: 00 20 90 e5 ldr        r2, [r0]
00006A44: 50 10 9f e5 ldr        r1, [pc, #0x50] ; [0x00006A9C]=0x000025F9
00006A48: 08 e0 8d e2 add        lr, sp, #8
00006A4C: 00 30 a0 e3 mov        r3, #0
00006A50: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009051; '0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpirit Blade IIIChar'
00006A54: 0f 00 02 e2 and        r0, r2, #0xf
00006A58: 03 40 4e e0 sub        r4, lr, r3
00006A5C: 01 30 83 e2 add        r3, r3, #1
00006A60: 22 22 b0 e1 lsrs       r2, r2, #4
00006A64: 00 00 d1 e7 ldrb       r0, [r1, r0]
00006A68: 07 00 c4 e5 strb       r0, [r4, #7]
00006A6C: f8 ff ff 1a bne        #0x6a54
00006A70: 28 20 9f e5 ldr        r2, [pc, #0x28] ; [0x00006AA0]=0x00003726
00006A74: 03 00 4e e0 sub        r0, lr, r3
00006A78: 08 00 80 e2 add        r0, r0, #8
00006A7C: 01 10 a0 e3 mov        r1, #1
00006A80: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000A1AE
00006A84: 09 00 8d e8 stm        sp, {r0, r3}
00006A88: 0c 00 a0 e1 mov        r0, ip
00006A8C: 02 30 a0 e3 mov        r3, #2
00006A90: 57 fc ff eb bl         #0x5bf4
00006A94: 08 d0 4b e2 sub        sp, fp, #8
00006A98: 10 8c bd e8 pop        {r4, sl, fp, pc}
00006A9C: f9 25 00 00 strdeq     r2, r3, [r0], -sb
00006AA0: 26 37 00 00 andeq      r3, r0, r6, lsr #14
00006AA4: 10 4c 2d e9 push       {r4, sl, fp, lr}
00006AA8: 08 b0 8d e2 add        fp, sp, #8
00006AAC: 10 d0 4d e2 sub        sp, sp, #0x10
00006AB0: 01 c0 a0 e1 mov        ip, r1
00006AB4: 00 20 d0 e5 ldrb       r2, [r0]
00006AB8: 50 10 9f e5 ldr        r1, [pc, #0x50] ; [0x00006B10]=0x00002585
00006ABC: 0a e0 4b e2 sub        lr, fp, #0xa
00006AC0: 00 30 a0 e3 mov        r3, #0
00006AC4: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x00009051; '0123456789abcdefconsole languagecamera: fallbackFinishing ThrustSpirit ReckoningSpirit Blade IIIChar'
00006AC8: 0f 00 02 e2 and        r0, r2, #0xf
00006ACC: 03 40 4e e0 sub        r4, lr, r3
00006AD0: 01 30 83 e2 add        r3, r3, #1
00006AD4: 22 22 b0 e1 lsrs       r2, r2, #4
00006AD8: 00 00 d1 e7 ldrb       r0, [r1, r0]
00006ADC: 01 00 c4 e5 strb       r0, [r4, #1]
00006AE0: f8 ff ff 1a bne        #0x6ac8
00006AE4: 28 20 9f e5 ldr        r2, [pc, #0x28] ; [0x00006B14]=0x000036B2
00006AE8: 03 00 4e e0 sub        r0, lr, r3
00006AEC: 02 00 80 e2 add        r0, r0, #2
00006AF0: 01 10 a0 e3 mov        r1, #1
00006AF4: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000A1AE
00006AF8: 09 00 8d e8 stm        sp, {r0, r3}
00006AFC: 0c 00 a0 e1 mov        r0, ip
00006B00: 02 30 a0 e3 mov        r3, #2
00006B04: 3a fc ff eb bl         #0x5bf4
00006B08: 08 d0 4b e2 sub        sp, fp, #8
00006B0C: 10 8c bd e8 pop        {r4, sl, fp, pc}
00006B10: 85 25 00 00 andeq      r2, r0, r5, lsl #11
00006B14: b2 36 00 00 strheq     r3, [r0], -r2
00006B18: 00 48 2d e9 push       {fp, lr}
00006B1C: 0d b0 a0 e1 mov        fp, sp
00006B20: 20 d0 4d e2 sub        sp, sp, #0x20
00006B24: 40 40 9f e5 ldr        r4, [pc, #0x40] ; [0x00006B6C]=0xFFFFF9DC
00006B28: 40 50 9f e5 ldr        r5, [pc, #0x40] ; [0x00006B70]=0xFFFFF9EC
00006B2C: 40 c0 9f e5 ldr        ip, [pc, #0x40] ; [0x00006B74]=0x0000222D
00006B30: 04 40 8f e0 add        r4, pc, r4 ; plugin+0x00006514
00006B34: 08 e0 9b e5 ldr        lr, [fp, #8]
00006B38: 05 50 8f e0 add        r5, pc, r5 ; plugin+0x0000652C
00006B3C: 0f 00 8d e8 stm        sp, {r0, r1, r2, r3}
00006B40: 08 00 8d e2 add        r0, sp, #8
00006B44: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x00008D79
00006B48: 18 00 8d e5 str        r0, [sp, #0x18]
00006B4C: 0d 00 a0 e1 mov        r0, sp
00006B50: 10 10 8d e2 add        r1, sp, #0x10
00006B54: 10 00 8d e5 str        r0, [sp, #0x10]
00006B58: 0c 00 a0 e1 mov        r0, ip
00006B5C: 0e 20 a0 e1 mov        r2, lr
00006B60: 1c 40 8d e5 str        r4, [sp, #0x1c]
00006B64: 14 50 8d e5 str        r5, [sp, #0x14]
00006B68: d2 00 00 eb bl         #0x6eb8
00006B6C: dc f9 ff ff .byte      0xdc, 0xf9, 0xff, 0xff
00006B70: ec f9 ff ff .byte      0xec, 0xf9, 0xff, 0xff
00006B74: 2d 22 00 00 andeq      r2, r0, sp, lsr #4
00006B78: 00 00 00 00 andeq      r0, r0, r0
00006B7C: 00 00 00 00 andeq      r0, r0, r0
00006B80: f0 4d 2d e9 push       {r4, r5, r6, r7, r8, sl, fp, lr}
00006B84: 18 b0 8d e2 add        fp, sp, #0x18
00006B88: 02 30 a0 e1 mov        r3, r2
00006B8C: 01 20 a0 e1 mov        r2, r1
00006B90: 07 c0 53 e2 subs       ip, r3, #7
00006B94: 00 10 a0 e3 mov        r1, #0
00006B98: 01 c0 a0 31 movlo      ip, r1
00006B9C: 00 00 53 e3 cmp        r3, #0
00006BA0: 89 00 00 0a beq        #0x6dcc
00006BA4: 03 70 82 e2 add        r7, r2, #3
00006BA8: c0 82 9f e5 ldr        r8, [pc, #0x2c0] ; [0x00006E70]=0x000035F0
00006BAC: 03 70 c7 e3 bic        r7, r7, #3
00006BB0: 80 50 08 e3 movw       r5, #0x8080
00006BB4: 02 e0 47 e0 sub        lr, r7, r2
00006BB8: 08 80 8f e0 add        r8, pc, r8 ; plugin+0x0000A1B0
00006BBC: 80 50 48 e3 movt       r5, #0x8080 ; constant=0x80808080
00006BC0: 04 00 00 ea b          #0x6bd8
00006BC4: 41 00 77 e3 cmn        r7, #0x41
00006BC8: 85 00 00 ca bgt        #0x6de4
00006BCC: 01 10 86 e2 add        r1, r6, #1
00006BD0: 03 00 51 e1 cmp        r1, r3
00006BD4: 7c 00 00 2a bhs        #0x6dcc
00006BD8: 01 40 82 e0 add        r4, r2, r1
00006BDC: d0 40 d4 e1 ldrsb      r4, [r4]
00006BE0: 00 00 54 e3 cmp        r4, #0
00006BE4: 17 00 00 4a bmi        #0x6c48
00006BE8: 01 40 4e e0 sub        r4, lr, r1
00006BEC: 03 00 14 e3 tst        r4, #3
00006BF0: 02 00 00 0a beq        #0x6c00
00006BF4: 01 10 81 e2 add        r1, r1, #1
00006BF8: f4 ff ff ea b          #0x6bd0
00006BFC: 08 10 81 e2 add        r1, r1, #8
00006C00: 0c 00 51 e1 cmp        r1, ip
00006C04: 05 00 00 2a bhs        #0x6c20
00006C08: 02 40 a0 e1 mov        r4, r2
00006C0C: 01 60 b4 e7 ldr        r6, [r4, r1]!
00006C10: 04 40 94 e5 ldr        r4, [r4, #4]
00006C14: 06 40 84 e1 orr        r4, r4, r6
00006C18: 05 00 14 e1 tst        r4, r5
00006C1C: f6 ff ff 0a beq        #0x6bfc
00006C20: 03 00 51 e1 cmp        r1, r3
00006C24: e9 ff ff 2a bhs        #0x6bd0
00006C28: 01 40 82 e0 add        r4, r2, r1
00006C2C: d0 40 d4 e1 ldrsb      r4, [r4]
00006C30: 00 00 54 e3 cmp        r4, #0
00006C34: e5 ff ff 4a bmi        #0x6bd0
00006C38: 01 10 81 e2 add        r1, r1, #1
00006C3C: 01 00 53 e1 cmp        r3, r1
00006C40: f8 ff ff 1a bne        #0x6c28
00006C44: 60 00 00 ea b          #0x6dcc
00006C48: 74 60 ef e6 uxtb       r6, r4
00006C4C: 06 40 d8 e7 ldrb       r4, [r8, r6]
00006C50: 76 7f 8f e2 add        r7, pc, #0x1d8 ; plugin+0x00006E30
00006C54: 04 00 54 e3 cmp        r4, #4
00006C58: 17 00 00 0a beq        #0x6cbc
00006C5C: 03 00 54 e3 cmp        r4, #3
00006C60: 08 00 00 0a beq        #0x6c88
00006C64: 02 00 54 e3 cmp        r4, #2
00006C68: 6a 00 00 1a bne        #0x6e18
00006C6C: 01 60 81 e2 add        r6, r1, #1
00006C70: 03 00 56 e1 cmp        r6, r3
00006C74: 58 00 00 2a bhs        #0x6ddc
00006C78: 06 40 82 e0 add        r4, r2, r6
00006C7C: d0 70 d4 e1 ldrsb      r7, [r4]
00006C80: 6a 4f 8f e2 add        r4, pc, #0x1a8 ; plugin+0x00006E30
00006C84: ce ff ff ea b          #0x6bc4
00006C88: 01 40 81 e2 add        r4, r1, #1
00006C8C: 03 00 54 e1 cmp        r4, r3
00006C90: 51 00 00 2a bhs        #0x6ddc
00006C94: 04 40 d2 e7 ldrb       r4, [r2, r4]
00006C98: e0 00 56 e3 cmp        r6, #0xe0
00006C9C: 13 00 00 0a beq        #0x6cf0
00006CA0: 74 70 af e6 sxtb       r7, r4
00006CA4: ed 00 56 e3 cmp        r6, #0xed
00006CA8: 1a 00 00 1a bne        #0x6d18
00006CAC: 5f 4f 8f e2 add        r4, pc, #0x17c ; plugin+0x00006E30
00006CB0: 61 00 77 e3 cmn        r7, #0x61
00006CB4: 3d 00 00 da ble        #0x6db0
00006CB8: 49 00 00 ea b          #0x6de4
00006CBC: 01 40 81 e2 add        r4, r1, #1
00006CC0: 03 00 54 e1 cmp        r4, r3
00006CC4: 44 00 00 2a bhs        #0x6ddc
00006CC8: 04 40 d2 e7 ldrb       r4, [r2, r4]
00006CCC: f0 00 56 e3 cmp        r6, #0xf0
00006CD0: 0b 00 00 0a beq        #0x6d04
00006CD4: 74 70 af e6 sxtb       r7, r4
00006CD8: f4 00 56 e3 cmp        r6, #0xf4
00006CDC: 14 00 00 1a bne        #0x6d34
00006CE0: 52 4f 8f e2 add        r4, pc, #0x148 ; plugin+0x00006E30
00006CE4: 71 00 77 e3 cmn        r7, #0x71
00006CE8: 18 00 00 da ble        #0x6d50
00006CEC: 3c 00 00 ea b          #0x6de4
00006CF0: 4e 6f 8f e2 add        r6, pc, #0x138 ; plugin+0x00006E30
00006CF4: e0 40 04 e2 and        r4, r4, #0xe0
00006CF8: a0 00 54 e3 cmp        r4, #0xa0
00006CFC: 2b 00 00 0a beq        #0x6db0
00006D00: 46 00 00 ea b          #0x6e20
00006D04: 49 6f 8f e2 add        r6, pc, #0x124 ; plugin+0x00006E30
00006D08: 90 40 44 e2 sub        r4, r4, #0x90
00006D0C: 30 00 54 e3 cmp        r4, #0x30
00006D10: 0e 00 00 3a blo        #0x6d50
00006D14: 41 00 00 ea b          #0x6e20
00006D18: e1 40 46 e2 sub        r4, r6, #0xe1
00006D1C: 0c 00 54 e3 cmp        r4, #0xc
00006D20: 1b 00 00 2a bhs        #0x6d94
00006D24: 41 4f 8f e2 add        r4, pc, #0x104 ; plugin+0x00006E30
00006D28: 40 00 77 e3 cmn        r7, #0x40
00006D2C: 1f 00 00 ba blt        #0x6db0
00006D30: 2b 00 00 ea b          #0x6de4
00006D34: f4 40 8f e2 add        r4, pc, #0xf4 ; plugin+0x00006E30
00006D38: ef 0a 64 f4 vld1.64    {d16, d17}, [r4:0x80]
00006D3C: f1 40 46 e2 sub        r4, r6, #0xf1
00006D40: 02 00 54 e3 cmp        r4, #2
00006D44: 27 00 00 8a bhi        #0x6de8
00006D48: 40 00 77 e3 cmn        r7, #0x40
00006D4C: 25 00 00 aa bge        #0x6de8
00006D50: 02 40 81 e2 add        r4, r1, #2
00006D54: 03 00 54 e1 cmp        r4, r3
00006D58: 1f 00 00 2a bhs        #0x6ddc
00006D5C: 04 40 82 e0 add        r4, r2, r4
00006D60: d0 60 d4 e1 ldrsb      r6, [r4]
00006D64: d4 40 8f e2 add        r4, pc, #0xd4 ; plugin+0x00006E40
00006D68: 41 00 76 e3 cmn        r6, #0x41
00006D6C: 1c 00 00 ca bgt        #0x6de4
00006D70: 03 60 81 e2 add        r6, r1, #3
00006D74: 03 00 56 e1 cmp        r6, r3
00006D78: 17 00 00 2a bhs        #0x6ddc
00006D7C: 06 40 82 e0 add        r4, r2, r6
00006D80: d0 70 d4 e1 ldrsb      r7, [r4]
00006D84: c4 40 8f e2 add        r4, pc, #0xc4 ; plugin+0x00006E50
00006D88: 40 00 77 e3 cmn        r7, #0x40
00006D8C: 8e ff ff ba blt        #0x6bcc
00006D90: 13 00 00 ea b          #0x6de4
00006D94: 94 40 8f e2 add        r4, pc, #0x94 ; plugin+0x00006E30
00006D98: ef 0a 64 f4 vld1.64    {d16, d17}, [r4:0x80]
00006D9C: fe 40 06 e2 and        r4, r6, #0xfe
00006DA0: ee 00 54 e3 cmp        r4, #0xee
00006DA4: 0f 00 00 1a bne        #0x6de8
00006DA8: 40 00 77 e3 cmn        r7, #0x40
00006DAC: 0d 00 00 aa bge        #0x6de8
00006DB0: 02 60 81 e2 add        r6, r1, #2
00006DB4: 03 00 56 e1 cmp        r6, r3
00006DB8: 07 00 00 2a bhs        #0x6ddc
00006DBC: 06 40 82 e0 add        r4, r2, r6
00006DC0: d0 70 d4 e1 ldrsb      r7, [r4]
00006DC4: 74 40 8f e2 add        r4, pc, #0x74 ; plugin+0x00006E40
00006DC8: 7d ff ff ea b          #0x6bc4
00006DCC: 00 10 a0 e3 mov        r1, #0
00006DD0: f4 20 c0 e1 strd       r2, r3, [r0, #4]
00006DD4: 00 10 80 e5 str        r1, [r0]
00006DD8: f0 8d bd e8 pop        {r4, r5, r6, r7, r8, sl, fp, pc}
00006DDC: 50 00 c0 f2 vmov.i32   q8, #0
00006DE0: 00 00 00 ea b          #0x6de8
00006DE4: ef 0a 64 f4 vld1.64    {d16, d17}, [r4:0x80]
00006DE8: 70 20 8f e2 add        r2, pc, #0x70 ; plugin+0x00006E60
00006DEC: 08 30 80 e2 add        r3, r0, #8
00006DF0: ef 2a 62 f4 vld1.64    {d18, d19}, [r2:0x80]
00006DF4: e0 04 72 f3 vshl.u64   q8, q8, q9
00006DF8: b1 01 60 f2 vorr       d16, d16, d17
00006DFC: 90 2b 10 ee vmov.32    r2, d16[0]
00006E00: bf 08 c3 f4 vst1.32    {d16[1]}, [r3:0x20]
00006E04: 01 10 82 e1 orr        r1, r2, r1
00006E08: 04 10 80 e5 str        r1, [r0, #4]
00006E0C: 01 10 a0 e3 mov        r1, #1
00006E10: 00 10 80 e5 str        r1, [r0]
00006E14: f0 8d bd e8 pop        {r4, r5, r6, r7, r8, sl, fp, pc}
00006E18: ef 0a 67 f4 vld1.64    {d16, d17}, [r7:0x80]
00006E1C: f1 ff ff ea b          #0x6de8
00006E20: ef 0a 66 f4 vld1.64    {d16, d17}, [r6:0x80]
00006E24: ef ff ff ea b          #0x6de8
00006E28: 00 f0 20 e3 nop        
00006E2C: 00 f0 20 e3 nop        
00006E30: 01 00 00 00 andeq      r0, r0, r1
00006E34: 00 00 00 00 andeq      r0, r0, r0
00006E38: 01 00 00 00 andeq      r0, r0, r1
00006E3C: 00 00 00 00 andeq      r0, r0, r0
00006E40: 01 00 00 00 andeq      r0, r0, r1
00006E44: 00 00 00 00 andeq      r0, r0, r0
00006E48: 02 00 00 00 andeq      r0, r0, r2
00006E4C: 00 00 00 00 andeq      r0, r0, r0
00006E50: 01 00 00 00 andeq      r0, r0, r1
00006E54: 00 00 00 00 andeq      r0, r0, r0
00006E58: 03 00 00 00 andeq      r0, r0, r3
00006E5C: 00 00 00 00 andeq      r0, r0, r0
00006E60: 20 00 00 00 andeq      r0, r0, r0, lsr #32
00006E64: 00 00 00 00 andeq      r0, r0, r0
00006E68: 28 00 00 00 andeq      r0, r0, r8, lsr #32
00006E6C: 00 00 00 00 andeq      r0, r0, r0
00006E70: f0 35 00 00 strdeq     r3, r4, [r0], -r0
00006E74: e0 4f 2d e9 push       {r5, r6, r7, r8, sb, sl, fp, lr}
00006E78: 18 b0 8d e2 add        fp, sp, #0x18
00006E7C: 03 00 8d e8 stm        sp, {r0, r1}
00006E80: 0d 10 a0 e1 mov        r1, sp
00006E84: 24 00 9f e5 ldr        r0, [pc, #0x24] ; [0x00006EB0]=0x000085D0
00006E88: 00 00 9f e7 ldr        r0, [pc, r0] ; [0x0000F460]=0x00005934; relocated pointer -> plugin+0x00005934
00006E8C: 10 10 8d e5 str        r1, [sp, #0x10]
00006E90: 08 10 8d e2 add        r1, sp, #8
00006E94: 14 00 8d e5 str        r0, [sp, #0x14]
00006E98: 0c 00 8d e5 str        r0, [sp, #0xc]
00006E9C: 04 00 8d e2 add        r0, sp, #4
00006EA0: 08 00 8d e5 str        r0, [sp, #8]
00006EA4: 08 00 9f e5 ldr        r0, [pc, #8] ; [0x00006EB4]=0x000020B0
00006EA8: 00 00 8f e0 add        r0, pc, r0 ; plugin+0x00008F60; ' index out of bounds: the len is '
00006EAC: 01 00 00 eb bl         #0x6eb8
00006EB0: d0 85 00 00 ldrdeq     r8, sb, [r0], -r0
00006EB4: b0 20 00 00 strheq     r2, [r0], -r0
00006EB8: 00 48 2d e9 push       {fp, lr}
00006EBC: 0d b0 a0 e1 mov        fp, sp
00006EC0: 18 d0 4d e2 sub        sp, sp, #0x18
00006EC4: 03 00 8d e9 stmib      sp, {r0, r1}
00006EC8: 01 00 a0 e3 mov        r0, #1
00006ECC: b4 01 cd e1 strh       r0, [sp, #0x14]
00006ED0: 04 00 8d e2 add        r0, sp, #4
00006ED4: 0c 00 8d e5 str        r0, [sp, #0xc]
00006ED8: 0c 00 8d e2 add        r0, sp, #0xc
00006EDC: 10 20 8d e5 str        r2, [sp, #0x10]
00006EE0: 8a f8 ff eb bl         #0x5110
00006EE4: f0 48 2d e9 push       {r4, r5, r6, r7, fp, lr}
00006EE8: 10 b0 8d e2 add        fp, sp, #0x10
00006EEC: 08 50 90 e5 ldr        r5, [r0, #8]
00006EF0: 50 00 90 e8 ldm        r0, {r4, r6}
00006EF4: 00 00 d5 e5 ldrb       r0, [r5]
00006EF8: 00 00 50 e3 cmp        r0, #0
00006EFC: 0c 00 00 0a beq        #0x6f34
00006F00: 4c 20 9f e5 ldr        r2, [pc, #0x4c] ; [0x00006F54]=0x00002527
00006F04: 04 00 a0 e1 mov        r0, r4
00006F08: 0c 30 96 e5 ldr        r3, [r6, #0xc]
00006F0C: 01 70 a0 e1 mov        r7, r1
00006F10: 02 20 8f e0 add        r2, pc, r2 ; plugin+0x0000943F; '    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not yet determinedcam'
00006F14: 02 10 a0 e1 mov        r1, r2
00006F18: 04 20 a0 e3 mov        r2, #4
00006F1C: 33 ff 2f e1 blx        r3
00006F20: 07 10 a0 e1 mov        r1, r7
00006F24: 00 00 50 e3 cmp        r0, #0
00006F28: 01 00 00 0a beq        #0x6f34
00006F2C: 01 00 a0 e3 mov        r0, #1
00006F30: f0 88 bd e8 pop        {r4, r5, r6, r7, fp, pc}
00006F34: 0a 00 41 e2 sub        r0, r1, #0xa
00006F38: 10 20 96 e5 ldr        r2, [r6, #0x10]
00006F3C: 10 0f 6f e1 clz        r0, r0
00006F40: a0 02 a0 e1 lsr        r0, r0, #5
00006F44: 00 00 c5 e5 strb       r0, [r5]
00006F48: 04 00 a0 e1 mov        r0, r4
00006F4C: f0 48 bd e8 pop        {r4, r5, r6, r7, fp, lr}
00006F50: 12 ff 2f e1 bx         r2
00006F54: 27 25 00 00 andeq      r2, r0, r7, lsr #10
00006F58: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00006F5C: 1c b0 8d e2 add        fp, sp, #0x1c
00006F60: 14 d0 4d e2 sub        sp, sp, #0x14
00006F64: 00 51 00 e3 movw       r5, #0x100
00006F68: 0a ca 00 e3 movw       ip, #0xa0a
00006F6C: 80 90 08 e3 movw       sb, #0x8080
00006F70: 10 10 8d e5 str        r1, [sp, #0x10]
00006F74: 00 10 90 e5 ldr        r1, [r0]
00006F78: 01 51 40 e3 movt       r5, #0x101 ; constant=0x01010100
00006F7C: 04 10 8d e5 str        r1, [sp, #4]
00006F80: 0a ca 40 e3 movt       ip, #0xa0a ; constant=0x0A0A0A0A
00006F84: 04 10 90 e5 ldr        r1, [r0, #4]
00006F88: 80 90 48 e3 movt       sb, #0x8080 ; constant=0x80808080
00006F8C: 08 00 90 e5 ldr        r0, [r0, #8]
00006F90: 00 80 a0 e3 mov        r8, #0
00006F94: 00 a0 a0 e3 mov        sl, #0
00006F98: 00 60 a0 e3 mov        r6, #0
00006F9C: 00 10 8d e5 str        r1, [sp]
00006FA0: 0c 00 8d e5 str        r0, [sp, #0xc]
00006FA4: 10 00 00 ea b          #0x6fec
00006FA8: 00 30 9d e5 ldr        r3, [sp]
00006FAC: 08 20 47 e0 sub        r2, r7, r8
00006FB0: 0c 70 9d e5 ldr        r7, [sp, #0xc]
00006FB4: 10 10 9d e5 ldr        r1, [sp, #0x10]
00006FB8: 0c 30 93 e5 ldr        r3, [r3, #0xc]
00006FBC: 00 00 c7 e5 strb       r0, [r7]
00006FC0: 08 10 81 e0 add        r1, r1, r8
00006FC4: 04 00 9d e5 ldr        r0, [sp, #4]
00006FC8: 33 ff 2f e1 blx        r3
00006FCC: 0a c0 a0 e1 mov        ip, sl
00006FD0: 08 a0 9d e5 ldr        sl, [sp, #8]
00006FD4: 09 20 a0 e1 mov        r2, sb
00006FD8: 80 90 08 e3 movw       sb, #0x8080
00006FDC: 04 80 a0 e1 mov        r8, r4
00006FE0: 80 90 48 e3 movt       sb, #0x8080 ; constant=0x80808080
00006FE4: 00 00 50 e3 cmp        r0, #0
00006FE8: 6d 00 00 1a bne        #0x71a4
00006FEC: 01 00 16 e3 tst        r6, #1
00006FF0: 68 00 00 1a bne        #0x7198
00006FF4: 0a 00 52 e1 cmp        r2, sl
00006FF8: 02 00 00 2a bhs        #0x7008
00006FFC: 46 00 00 ea b          #0x711c
00007000: 02 00 5a e1 cmp        sl, r2
00007004: 44 00 00 8a bhi        #0x711c
00007008: 10 00 9d e5 ldr        r0, [sp, #0x10]
0000700C: 0a e0 42 e0 sub        lr, r2, sl
00007010: 07 00 5e e3 cmp        lr, #7
00007014: 0a 70 80 e0 add        r7, r0, sl
00007018: 09 00 00 8a bhi        #0x7044
0000701C: 0a 00 52 e1 cmp        r2, sl
00007020: 3c 00 00 0a beq        #0x7118
00007024: 00 30 a0 e3 mov        r3, #0
00007028: 03 00 d7 e7 ldrb       r0, [r7, r3]
0000702C: 0a 00 50 e3 cmp        r0, #0xa
00007030: 2d 00 00 0a beq        #0x70ec
00007034: 01 30 83 e2 add        r3, r3, #1
00007038: 03 00 5e e1 cmp        lr, r3
0000703C: f9 ff ff 1a bne        #0x7028
00007040: 34 00 00 ea b          #0x7118
00007044: 03 00 87 e2 add        r0, r7, #3
00007048: 03 00 c0 e3 bic        r0, r0, #3
0000704C: 07 10 50 e0 subs       r1, r0, r7
00007050: 02 00 00 1a bne        #0x7060
00007054: 08 30 4e e2 sub        r3, lr, #8
00007058: 00 10 a0 e3 mov        r1, #0
0000705C: 09 00 00 ea b          #0x7088
00007060: 00 30 a0 e3 mov        r3, #0
00007064: 03 00 d7 e7 ldrb       r0, [r7, r3]
00007068: 0a 00 50 e3 cmp        r0, #0xa
0000706C: 1e 00 00 0a beq        #0x70ec
00007070: 01 30 83 e2 add        r3, r3, #1
00007074: 03 00 51 e1 cmp        r1, r3
00007078: f9 ff ff 1a bne        #0x7064
0000707C: 08 30 4e e2 sub        r3, lr, #8
00007080: 03 00 51 e1 cmp        r1, r3
00007084: 0e 00 00 8a bhi        #0x70c4
00007088: 07 00 a0 e1 mov        r0, r7
0000708C: 01 60 b0 e7 ldr        r6, [r0, r1]!
00007090: 04 00 90 e5 ldr        r0, [r0, #4]
00007094: 0c 40 26 e0 eor        r4, r6, ip
00007098: 04 40 45 e0 sub        r4, r5, r4
0000709C: 0c 00 20 e0 eor        r0, r0, ip
000070A0: 06 60 84 e1 orr        r6, r4, r6
000070A4: 00 40 45 e0 sub        r4, r5, r0
000070A8: 09 60 06 e0 and        r6, r6, sb
000070AC: 00 00 84 e1 orr        r0, r4, r0
000070B0: 00 00 06 e0 and        r0, r6, r0
000070B4: 09 00 50 e1 cmp        r0, sb
000070B8: 01 00 00 1a bne        #0x70c4
000070BC: 08 10 81 e2 add        r1, r1, #8
000070C0: ee ff ff ea b          #0x7080
000070C4: 01 00 5e e1 cmp        lr, r1
000070C8: 12 00 00 0a beq        #0x7118
000070CC: 01 00 d7 e7 ldrb       r0, [r7, r1]
000070D0: 0a 00 50 e3 cmp        r0, #0xa
000070D4: 03 00 00 0a beq        #0x70e8
000070D8: 01 10 81 e2 add        r1, r1, #1
000070DC: 01 00 5e e1 cmp        lr, r1
000070E0: f9 ff ff 1a bne        #0x70cc
000070E4: 0b 00 00 ea b          #0x7118
000070E8: 01 30 a0 e1 mov        r3, r1
000070EC: 0a 00 83 e0 add        r0, r3, sl
000070F0: 01 a0 80 e2 add        sl, r0, #1
000070F4: 02 00 50 e1 cmp        r0, r2
000070F8: c0 ff ff 2a bhs        #0x7000
000070FC: 03 00 d7 e7 ldrb       r0, [r7, r3]
00007100: 0a 00 50 e3 cmp        r0, #0xa
00007104: bd ff ff 1a bne        #0x7000
00007108: 00 60 a0 e3 mov        r6, #0
0000710C: 0a 40 a0 e1 mov        r4, sl
00007110: 0a 70 a0 e1 mov        r7, sl
00007114: 05 00 00 ea b          #0x7130
00007118: 02 a0 a0 e1 mov        sl, r2
0000711C: 01 60 a0 e3 mov        r6, #1
00007120: 08 40 a0 e1 mov        r4, r8
00007124: 02 70 a0 e1 mov        r7, r2
00007128: 08 00 52 e1 cmp        r2, r8
0000712C: 19 00 00 0a beq        #0x7198
00007130: 0c 00 9d e5 ldr        r0, [sp, #0xc]
00007134: 02 90 a0 e1 mov        sb, r2
00007138: 08 a0 8d e5 str        sl, [sp, #8]
0000713C: 0c a0 a0 e1 mov        sl, ip
00007140: 00 00 d0 e5 ldrb       r0, [r0]
00007144: 00 00 50 e3 cmp        r0, #0
00007148: 08 00 00 0a beq        #0x7170
0000714C: 00 00 9d e5 ldr        r0, [sp]
00007150: 04 20 a0 e3 mov        r2, #4
00007154: 0c 30 90 e5 ldr        r3, [r0, #0xc]
00007158: 04 00 9d e5 ldr        r0, [sp, #4]
0000715C: 4c 10 9f e5 ldr        r1, [pc, #0x4c] ; [0x000071B0]=0x000022D7
00007160: 01 10 8f e0 add        r1, pc, r1 ; plugin+0x0000943F; '    fallbackBug Blowprojection: row-vectorprojection: column-vectorprojection: not yet determinedcam'
00007164: 33 ff 2f e1 blx        r3
00007168: 00 00 50 e3 cmp        r0, #0
0000716C: 0c 00 00 1a bne        #0x71a4
00007170: 00 00 a0 e3 mov        r0, #0
00007174: 08 00 57 e1 cmp        r7, r8
00007178: 8a ff ff 0a beq        #0x6fa8
0000717C: 10 00 9d e5 ldr        r0, [sp, #0x10]
00007180: 07 00 80 e0 add        r0, r0, r7
00007184: 01 00 50 e5 ldrb       r0, [r0, #-1]
00007188: 0a 00 40 e2 sub        r0, r0, #0xa
0000718C: 10 0f 6f e1 clz        r0, r0
00007190: a0 02 a0 e1 lsr        r0, r0, #5
00007194: 83 ff ff ea b          #0x6fa8
00007198: 00 00 a0 e3 mov        r0, #0
0000719C: 1c d0 4b e2 sub        sp, fp, #0x1c
000071A0: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000071A4: 01 00 a0 e3 mov        r0, #1
000071A8: 1c d0 4b e2 sub        sp, fp, #0x1c
000071AC: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
000071B0: d7 22 00 00 ldrdeq     r2, r3, [r0], -r7
000071B4: 00 48 2d e9 push       {fp, lr}
000071B8: 0d b0 a0 e1 mov        fp, sp
000071BC: 02 30 a0 e1 mov        r3, r2
000071C0: 01 00 12 e3 tst        r2, #1
000071C4: 05 00 00 1a bne        #0x71e0
000071C8: 1c c0 9f e5 ldr        ip, [pc, #0x1c] ; [0x000071EC]=0x000081F0
000071CC: 01 20 a0 e1 mov        r2, r1
000071D0: 0c c0 8f e0 add        ip, pc, ip ; plugin+0x0000F3C8
000071D4: 0c 10 a0 e1 mov        r1, ip
000071D8: 00 48 bd e8 pop        {fp, lr}
000071DC: 49 fc ff ea b          #0x6308
000071E0: a3 20 a0 e1 lsr        r2, r3, #1
000071E4: 00 48 bd e8 pop        {fp, lr}
000071E8: 5a ff ff ea b          #0x6f58
000071EC: f0 81 00 00 strdeq     r8, sb, [r0], -r0
000071F0: 00 48 2d e9 push       {fp, lr}
000071F4: 0d b0 a0 e1 mov        fp, sp
000071F8: 10 00 51 e3 cmp        r1, #0x10
000071FC: 13 00 00 3a blo        #0x7250
00007200: 00 20 60 e2 rsb        r2, r0, #0
00007204: 03 c0 02 e2 and        ip, r2, #3
00007208: 0c 20 80 e0 add        r2, r0, ip
0000720C: 02 00 50 e1 cmp        r0, r2
00007210: 04 00 00 2a bhs        #0x7228
00007214: 00 e0 a0 e3 mov        lr, #0
00007218: 0c 30 a0 e1 mov        r3, ip
0000721C: 01 e0 c0 e4 strb       lr, [r0], #1
00007220: 01 30 53 e2 subs       r3, r3, #1
00007224: fc ff ff 1a bne        #0x721c
00007228: 0c 10 41 e0 sub        r1, r1, ip
0000722C: 03 00 c1 e3 bic        r0, r1, #3
00007230: 00 00 82 e0 add        r0, r2, r0
00007234: 00 00 52 e1 cmp        r2, r0
00007238: 03 00 00 2a bhs        #0x724c
0000723C: 00 30 a0 e3 mov        r3, #0
00007240: 04 30 82 e4 str        r3, [r2], #4
00007244: 00 00 52 e1 cmp        r2, r0
00007248: fc ff ff 3a blo        #0x7240
0000724C: 03 10 01 e2 and        r1, r1, #3
00007250: 01 20 80 e0 add        r2, r0, r1
00007254: 02 00 50 e1 cmp        r0, r2
00007258: 0a 00 00 2a bhs        #0x7288
0000725C: 08 00 51 e3 cmp        r1, #8
00007260: 04 00 00 3a blo        #0x7278
00007264: 08 30 01 e2 and        r3, r1, #8
00007268: 10 00 c0 f2 vmov.i32   d16, #0
0000726C: 03 00 51 e1 cmp        r1, r3
00007270: 03 07 40 f4 vst1.8     {d16}, [r0], r3
00007274: 00 88 bd 08 popeq      {fp, pc}
00007278: 00 10 a0 e3 mov        r1, #0
0000727C: 01 10 c0 e4 strb       r1, [r0], #1
00007280: 02 00 50 e1 cmp        r0, r2
00007284: fc ff ff 1a bne        #0x727c
00007288: 00 88 bd e8 pop        {fp, pc}
0000728C: f0 4f 2d e9 push       {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00007290: 1c b0 8d e2 add        fp, sp, #0x1c
00007294: 0c d0 4d e2 sub        sp, sp, #0xc
00007298: 10 00 52 e3 cmp        r2, #0x10
0000729C: 32 00 00 3a blo        #0x736c
000072A0: 00 30 60 e2 rsb        r3, r0, #0
000072A4: 03 80 03 e2 and        r8, r3, #3
000072A8: 08 30 80 e0 add        r3, r0, r8
000072AC: 03 00 50 e1 cmp        r0, r3
000072B0: 06 00 00 2a bhs        #0x72d0
000072B4: 08 40 a0 e1 mov        r4, r8
000072B8: 00 70 a0 e1 mov        r7, r0
000072BC: 01 60 a0 e1 mov        r6, r1
000072C0: 01 50 d6 e4 ldrb       r5, [r6], #1
000072C4: 01 40 54 e2 subs       r4, r4, #1
000072C8: 01 50 c7 e4 strb       r5, [r7], #1
000072CC: fb ff ff 1a bne        #0x72c0
000072D0: 08 90 42 e0 sub        sb, r2, r8
000072D4: 08 a0 81 e0 add        sl, r1, r8
000072D8: 03 60 c9 e3 bic        r6, sb, #3
000072DC: 03 80 1a e2 ands       r8, sl, #3
000072E0: 06 e0 83 e0 add        lr, r3, r6
000072E4: 25 00 00 0a beq        #0x7380
000072E8: 08 10 8d e2 add        r1, sp, #8
000072EC: 04 50 68 e2 rsb        r5, r8, #4
000072F0: 00 20 a0 e3 mov        r2, #0
000072F4: 08 10 81 e1 orr        r1, r1, r8
000072F8: 01 00 15 e3 tst        r5, #1
000072FC: 08 20 8d e5 str        r2, [sp, #8]
00007300: 00 20 da 15 ldrbne     r2, [sl]
00007304: 88 41 a0 e1 lsl        r4, r8, #3
00007308: 00 20 c1 15 strbne     r2, [r1]
0000730C: 01 20 a0 13 movne      r2, #1
00007310: 02 00 15 e3 tst        r5, #2
00007314: 08 60 4a e0 sub        r6, sl, r8
00007318: 02 50 8a 10 addne      r5, sl, r2
0000731C: 02 10 81 10 addne      r1, r1, r2
00007320: b0 50 d5 11 ldrhne     r5, [r5]
00007324: b0 50 c1 11 strhne     r5, [r1]
00007328: 04 10 83 e2 add        r1, r3, #4
0000732C: 08 50 9d e5 ldr        r5, [sp, #8]
00007330: 0e 00 51 e1 cmp        r1, lr
00007334: 00 10 64 e2 rsb        r1, r4, #0
00007338: 18 00 00 2a bhs        #0x73a0
0000733C: 01 c0 a0 e1 mov        ip, r1
00007340: 18 10 01 e2 and        r1, r1, #0x18
00007344: 05 20 a0 e1 mov        r2, r5
00007348: 04 50 b6 e5 ldr        r5, [r6, #4]!
0000734C: 15 71 a0 e1 lsl        r7, r5, r1
00007350: 32 74 87 e1 orr        r7, r7, r2, lsr r4
00007354: 04 20 83 e2 add        r2, r3, #4
00007358: 08 70 83 e4 str        r7, [r3], #8
0000735C: 0e 00 53 e1 cmp        r3, lr
00007360: 02 30 a0 e1 mov        r3, r2
00007364: f6 ff ff 3a blo        #0x7344
00007368: 0e 00 00 ea b          #0x73a8
0000736C: 00 e0 a0 e1 mov        lr, r0
00007370: 02 30 8e e0 add        r3, lr, r2
00007374: 03 00 5e e1 cmp        lr, r3
00007378: 2e 00 00 3a blo        #0x7438
0000737C: 3b 00 00 ea b          #0x7470
00007380: 0e 00 53 e1 cmp        r3, lr
00007384: 26 00 00 2a bhs        #0x7424
00007388: 0a 10 a0 e1 mov        r1, sl
0000738C: 04 20 91 e4 ldr        r2, [r1], #4
00007390: 04 20 83 e4 str        r2, [r3], #4
00007394: 0e 00 53 e1 cmp        r3, lr
00007398: fb ff ff 3a blo        #0x738c
0000739C: 20 00 00 ea b          #0x7424
000073A0: 01 c0 a0 e1 mov        ip, r1
000073A4: 03 20 a0 e1 mov        r2, r3
000073A8: 00 30 a0 e3 mov        r3, #0
000073AC: 01 00 58 e3 cmp        r8, #1
000073B0: 04 30 cd e5 strb       r3, [sp, #4]
000073B4: 02 30 cd e5 strb       r3, [sp, #2]
000073B8: 05 00 00 1a bne        #0x73d4
000073BC: 04 10 8d e2 add        r1, sp, #4
000073C0: 00 70 a0 e3 mov        r7, #0
000073C4: 00 80 a0 e3 mov        r8, #0
000073C8: 01 00 1a e3 tst        sl, #1
000073CC: 08 00 00 1a bne        #0x73f4
000073D0: 0d 00 00 ea b          #0x740c
000073D4: 05 10 d6 e5 ldrb       r1, [r6, #5]
000073D8: 02 80 a0 e3 mov        r8, #2
000073DC: 04 30 d6 e5 ldrb       r3, [r6, #4]
000073E0: 04 30 cd e5 strb       r3, [sp, #4]
000073E4: 01 74 a0 e1 lsl        r7, r1, #8
000073E8: 02 10 8d e2 add        r1, sp, #2
000073EC: 01 00 1a e3 tst        sl, #1
000073F0: 05 00 00 0a beq        #0x740c
000073F4: 04 30 86 e2 add        r3, r6, #4
000073F8: 08 30 d3 e7 ldrb       r3, [r3, r8]
000073FC: 00 30 c1 e5 strb       r3, [r1]
00007400: 02 10 dd e5 ldrb       r1, [sp, #2]
00007404: 04 30 dd e5 ldrb       r3, [sp, #4]
00007408: 01 78 87 e1 orr        r7, r7, r1, lsl #16
0000740C: 03 10 87 e0 add        r1, r7, r3
00007410: 18 30 0c e2 and        r3, ip, #0x18
00007414: 03 60 c9 e3 bic        r6, sb, #3
00007418: 11 13 a0 e1 lsl        r1, r1, r3
0000741C: 35 14 81 e1 orr        r1, r1, r5, lsr r4
00007420: 00 10 82 e5 str        r1, [r2]
00007424: 06 10 8a e0 add        r1, sl, r6
00007428: 03 20 09 e2 and        r2, sb, #3
0000742C: 02 30 8e e0 add        r3, lr, r2
00007430: 03 00 5e e1 cmp        lr, r3
00007434: 0d 00 00 2a bhs        #0x7470
00007438: 08 00 52 e3 cmp        r2, #8
0000743C: 07 00 00 3a blo        #0x7460
00007440: 0e 70 41 e0 sub        r7, r1, lr
00007444: 08 00 77 e3 cmn        r7, #8
00007448: 04 00 00 8a bhi        #0x7460
0000744C: 08 70 02 e2 and        r7, r2, #8
00007450: 07 07 61 f4 vld1.8     {d16}, [r1], r7
00007454: 07 00 52 e1 cmp        r2, r7
00007458: 07 07 4e f4 vst1.8     {d16}, [lr], r7
0000745C: 03 00 00 0a beq        #0x7470
00007460: 01 20 d1 e4 ldrb       r2, [r1], #1
00007464: 01 20 ce e4 strb       r2, [lr], #1
00007468: 03 00 5e e1 cmp        lr, r3
0000746C: fb ff ff 1a bne        #0x7460
00007470: 1c d0 4b e2 sub        sp, fp, #0x1c
00007474: f0 8f bd e8 pop        {r4, r5, r6, r7, r8, sb, sl, fp, pc}
00007478: 01 c0 a0 e1 mov        ip, r1
0000747C: 00 30 a0 e1 mov        r3, r0
00007480: 04 00 52 e3 cmp        r2, #4
00007484: 15 00 00 3a blo        #0x74e0
00007488: 30 48 2d e9 push       {r4, r5, fp, lr}
0000748C: 08 b0 8d e2 add        fp, sp, #8
00007490: 04 00 42 e2 sub        r0, r2, #4
00007494: 1c 00 50 e3 cmp        r0, #0x1c
00007498: 13 00 00 3a blo        #0x74ec
0000749C: 03 10 4c e0 sub        r1, ip, r3
000074A0: 10 00 71 e3 cmn        r1, #0x10
000074A4: 10 00 00 8a bhi        #0x74ec
000074A8: 01 10 a0 e3 mov        r1, #1
000074AC: 20 e1 81 e0 add        lr, r1, r0, lsr #2
000074B0: 03 40 ce e3 bic        r4, lr, #3
000074B4: 04 11 8c e0 add        r1, ip, r4, lsl #2
000074B8: 04 01 83 e0 add        r0, r3, r4, lsl #2
000074BC: 04 21 42 e0 sub        r2, r2, r4, lsl #2
000074C0: 04 50 a0 e1 mov        r5, r4
000074C4: 8d 0a 6c f4 vld1.32    {d16, d17}, [ip]!
000074C8: 04 50 55 e2 subs       r5, r5, #4
000074CC: 8d 0a 43 f4 vst1.32    {d16, d17}, [r3]!
000074D0: fb ff ff 1a bne        #0x74c4
000074D4: 04 00 5e e1 cmp        lr, r4
000074D8: 05 00 00 1a bne        #0x74f4
000074DC: 09 00 00 ea b          #0x7508
000074E0: 0c 10 a0 e1 mov        r1, ip
000074E4: 03 00 a0 e1 mov        r0, r3
000074E8: 67 ff ff ea b          #0x728c
000074EC: 03 00 a0 e1 mov        r0, r3
000074F0: 0c 10 a0 e1 mov        r1, ip
000074F4: 04 30 91 e4 ldr        r3, [r1], #4
000074F8: 04 20 42 e2 sub        r2, r2, #4
000074FC: 04 30 80 e4 str        r3, [r0], #4
00007500: 03 00 52 e3 cmp        r2, #3
00007504: fa ff ff 8a bhi        #0x74f4
00007508: 30 48 bd e8 pop        {r4, r5, fp, lr}
0000750C: 5e ff ff ea b          #0x728c
00007510: 00 48 2d e9 push       {fp, lr}
00007514: 0d b0 a0 e1 mov        fp, sp
00007518: 04 00 51 e3 cmp        r1, #4
0000751C: 04 00 00 3a blo        #0x7534
00007520: 04 20 41 e2 sub        r2, r1, #4
00007524: 0c 00 52 e3 cmp        r2, #0xc
00007528: 03 00 00 2a bhs        #0x753c
0000752C: 00 20 a0 e1 mov        r2, r0
00007530: 0d 00 00 ea b          #0x756c
00007534: 00 20 a0 e1 mov        r2, r0
00007538: 10 00 00 ea b          #0x7580
0000753C: 01 30 a0 e3 mov        r3, #1
00007540: 22 e1 83 e0 add        lr, r3, r2, lsr #2
00007544: 03 c0 ce e3 bic        ip, lr, #3
00007548: 50 00 c0 f2 vmov.i32   q8, #0
0000754C: 0c 21 80 e0 add        r2, r0, ip, lsl #2
00007550: 0c 11 41 e0 sub        r1, r1, ip, lsl #2
00007554: 0c 30 a0 e1 mov        r3, ip
00007558: 8d 0a 40 f4 vst1.32    {d16, d17}, [r0]!
0000755C: 04 30 53 e2 subs       r3, r3, #4
00007560: fc ff ff 1a bne        #0x7558
00007564: 0c 00 5e e1 cmp        lr, ip
00007568: 04 00 00 0a beq        #0x7580
0000756C: 00 00 a0 e3 mov        r0, #0
00007570: 04 10 41 e2 sub        r1, r1, #4
00007574: 04 00 82 e4 str        r0, [r2], #4
00007578: 03 00 51 e3 cmp        r1, #3
0000757C: fb ff ff 8a bhi        #0x7570
00007580: 01 e0 82 e0 add        lr, r2, r1
00007584: 0e 00 52 e1 cmp        r2, lr
00007588: 10 00 00 2a bhs        #0x75d0
0000758C: 10 00 51 e3 cmp        r1, #0x10
00007590: 01 00 00 2a bhs        #0x759c
00007594: 02 30 a0 e1 mov        r3, r2
00007598: 08 00 00 ea b          #0x75c0
0000759C: 0f c0 c1 e3 bic        ip, r1, #0xf
000075A0: 50 00 c0 f2 vmov.i32   q8, #0
000075A4: 0c 30 82 e0 add        r3, r2, ip
000075A8: 0c 00 a0 e1 mov        r0, ip
000075AC: 0d 0a 42 f4 vst1.8     {d16, d17}, [r2]!
000075B0: 10 00 50 e2 subs       r0, r0, #0x10
000075B4: fc ff ff 1a bne        #0x75ac
000075B8: 0c 00 51 e1 cmp        r1, ip
000075BC: 00 88 bd 08 popeq      {fp, pc}
000075C0: 00 00 a0 e3 mov        r0, #0
000075C4: 01 00 c3 e4 strb       r0, [r3], #1
000075C8: 0e 00 53 e1 cmp        r3, lr
000075CC: fc ff ff 1a bne        #0x75c4
000075D0: 00 88 bd e8 pop        {fp, pc}
000075D4: 01 c0 a0 e1 mov        ip, r1
000075D8: 00 30 a0 e1 mov        r3, r0
000075DC: 04 00 52 e3 cmp        r2, #4
000075E0: 15 00 00 3a blo        #0x763c
000075E4: 30 48 2d e9 push       {r4, r5, fp, lr}
000075E8: 08 b0 8d e2 add        fp, sp, #8
000075EC: 04 00 42 e2 sub        r0, r2, #4
000075F0: 1c 00 50 e3 cmp        r0, #0x1c
000075F4: 13 00 00 3a blo        #0x7648
000075F8: 03 10 4c e0 sub        r1, ip, r3
000075FC: 10 00 71 e3 cmn        r1, #0x10
00007600: 10 00 00 8a bhi        #0x7648
00007604: 01 10 a0 e3 mov        r1, #1
00007608: 20 e1 81 e0 add        lr, r1, r0, lsr #2
0000760C: 03 40 ce e3 bic        r4, lr, #3
00007610: 04 11 8c e0 add        r1, ip, r4, lsl #2
00007614: 04 01 83 e0 add        r0, r3, r4, lsl #2
00007618: 04 21 42 e0 sub        r2, r2, r4, lsl #2
0000761C: 04 50 a0 e1 mov        r5, r4
00007620: 8d 0a 6c f4 vld1.32    {d16, d17}, [ip]!
00007624: 04 50 55 e2 subs       r5, r5, #4
00007628: 8d 0a 43 f4 vst1.32    {d16, d17}, [r3]!
0000762C: fb ff ff 1a bne        #0x7620
00007630: 04 00 5e e1 cmp        lr, r4
00007634: 05 00 00 1a bne        #0x7650
00007638: 09 00 00 ea b          #0x7664
0000763C: 0c 10 a0 e1 mov        r1, ip
00007640: 03 00 a0 e1 mov        r0, r3
00007644: 10 ff ff ea b          #0x728c
00007648: 03 00 a0 e1 mov        r0, r3
0000764C: 0c 10 a0 e1 mov        r1, ip
00007650: 04 30 91 e4 ldr        r3, [r1], #4
00007654: 04 20 42 e2 sub        r2, r2, #4
00007658: 04 30 80 e4 str        r3, [r0], #4
0000765C: 03 00 52 e3 cmp        r2, #3
00007660: fa ff ff 8a bhi        #0x7650
00007664: 30 48 bd e8 pop        {r4, r5, fp, lr}
00007668: 07 ff ff ea b          #0x728c
0000766C: 04 e0 2d e5 str        lr, [sp, #-4]!
00007670: 04 e0 9f e5 ldr        lr, [pc, #4] ; [0x0000767C]=0x00007D64
00007674: 0e e0 8f e0 add        lr, pc, lr ; plugin+0x0000F3E0
00007678: 08 f0 be e5 ldr        pc, [lr, #8]!
0000767C: 64 7d 00 00 andeq      r7, r0, r4, ror #26

forge_log_getLevel@plt:
00007680: 00 c6 8f e2 add        ip, pc, #0, #12
00007684: 07 ca 8c e2 add        ip, ip, #0x7000
00007688: 64 fd bc e5 ldr        pc, [ip, #0xd64]!

igSliderFloat@plt:
0000768C: 00 c6 8f e2 add        ip, pc, #0, #12
00007690: 07 ca 8c e2 add        ip, ip, #0x7000
00007694: 5c fd bc e5 ldr        pc, [ip, #0xd5c]!

ImFontAtlas_AddFontFromFileTTF@plt:
00007698: 00 c6 8f e2 add        ip, pc, #0, #12
0000769C: 07 ca 8c e2 add        ip, ip, #0x7000
000076A0: 54 fd bc e5 ldr        pc, [ip, #0xd54]!

igSetCurrentContext@plt:
000076A4: 00 c6 8f e2 add        ip, pc, #0, #12
000076A8: 07 ca 8c e2 add        ip, ip, #0x7000
000076AC: 4c fd bc e5 ldr        pc, [ip, #0xd4c]!

forge_hook_getContext@plt:
000076B0: 00 c6 8f e2 add        ip, pc, #0, #12
000076B4: 07 ca 8c e2 add        ip, ip, #0x7000
000076B8: 44 fd bc e5 ldr        pc, [ip, #0xd44]!

forge_mem_getMainHeapAddr@plt:
000076BC: 00 c6 8f e2 add        ip, pc, #0, #12
000076C0: 07 ca 8c e2 add        ip, ip, #0x7000
000076C4: 3c fd bc e5 ldr        pc, [ip, #0xd3c]!

igCheckbox@plt:
000076C8: 00 c6 8f e2 add        ip, pc, #0, #12
000076CC: 07 ca 8c e2 add        ip, ip, #0x7000
000076D0: 34 fd bc e5 ldr        pc, [ip, #0xd34]!

igTextUnformatted@plt:
000076D4: 00 c6 8f e2 add        ip, pc, #0, #12
000076D8: 07 ca 8c e2 add        ip, ip, #0x7000
000076DC: 2c fd bc e5 ldr        pc, [ip, #0xd2c]!

igButton@plt:
000076E0: 00 c6 8f e2 add        ip, pc, #0, #12
000076E4: 07 ca 8c e2 add        ip, ip, #0x7000
000076E8: 24 fd bc e5 ldr        pc, [ip, #0xd24]!

forge_log@plt:
000076EC: 00 c6 8f e2 add        ip, pc, #0, #12
000076F0: 07 ca 8c e2 add        ip, ip, #0x7000
000076F4: 1c fd bc e5 ldr        pc, [ip, #0xd1c]!

__deregister_frame_info@plt:
000076F8: 00 c6 8f e2 add        ip, pc, #0, #12
000076FC: 07 ca 8c e2 add        ip, ip, #0x7000
00007700: 14 fd bc e5 ldr        pc, [ip, #0xd14]!

igRadioButton_IntPtr@plt:
00007704: 00 c6 8f e2 add        ip, pc, #0, #12
00007708: 07 ca 8c e2 add        ip, ip, #0x7000
0000770C: 0c fd bc e5 ldr        pc, [ip, #0xd0c]!

igTreePop@plt:
00007710: 00 c6 8f e2 add        ip, pc, #0, #12
00007714: 07 ca 8c e2 add        ip, ip, #0x7000
00007718: 04 fd bc e5 ldr        pc, [ip, #0xd04]!

ImFont_CalcTextSizeA@plt:
0000771C: 00 c6 8f e2 add        ip, pc, #0, #12
00007720: 07 ca 8c e2 add        ip, ip, #0x7000
00007724: fc fc bc e5 ldr        pc, [ip, #0xcfc]!

ImDrawList_AddText_FontPtr@plt:
00007728: 00 c6 8f e2 add        ip, pc, #0, #12
0000772C: 07 ca 8c e2 add        ip, ip, #0x7000
00007730: f4 fc bc e5 ldr        pc, [ip, #0xcf4]!

forge_hook_create@plt:
00007734: 00 c6 8f e2 add        ip, pc, #0, #12
00007738: 07 ca 8c e2 add        ip, ip, #0x7000
0000773C: ec fc bc e5 ldr        pc, [ip, #0xcec]!

igSetAllocatorFunctions@plt:
00007740: 00 c6 8f e2 add        ip, pc, #0, #12
00007744: 07 ca 8c e2 add        ip, ip, #0x7000
00007748: e4 fc bc e5 ldr        pc, [ip, #0xce4]!

igTreeNode_Str@plt:
0000774C: 00 c6 8f e2 add        ip, pc, #0, #12
00007750: 07 ca 8c e2 add        ip, ip, #0x7000
00007754: dc fc bc e5 ldr        pc, [ip, #0xcdc]!

forge_mem_getMainTextAddr@plt:
00007758: 00 c6 8f e2 add        ip, pc, #0, #12
0000775C: 07 ca 8c e2 add        ip, ip, #0x7000
00007760: d4 fc bc e5 ldr        pc, [ip, #0xcd4]!

igGetIO_Nil@plt:
00007764: 00 c6 8f e2 add        ip, pc, #0, #12
00007768: 07 ca 8c e2 add        ip, ip, #0x7000
0000776C: cc fc bc e5 ldr        pc, [ip, #0xccc]!

igGetBackgroundDrawList_Nil@plt:
00007770: 00 c6 8f e2 add        ip, pc, #0, #12
00007774: 07 ca 8c e2 add        ip, ip, #0x7000
00007778: c4 fc bc e5 ldr        pc, [ip, #0xcc4]!

igGetFont@plt:
0000777C: 00 c6 8f e2 add        ip, pc, #0, #12
00007780: 07 ca 8c e2 add        ip, ip, #0x7000
00007784: bc fc bc e5 ldr        pc, [ip, #0xcbc]!

__register_frame_info@plt:
00007788: 00 c6 8f e2 add        ip, pc, #0, #12
0000778C: 07 ca 8c e2 add        ip, ip, #0x7000
00007790: b4 fc bc e5 ldr        pc, [ip, #0xcb4]!
00007794: 00 00 00 00 andeq      r0, r0, r0
00007798: 00 00 00 00 andeq      r0, r0, r0
0000779C: 00 00 00 00 andeq      r0, r0, r0
000077A0: 00 00 00 00 andeq      r0, r0, r0
000077A4: 00 00 00 00 andeq      r0, r0, r0
000077A8: 00 00 00 00 andeq      r0, r0, r0
000077AC: 00 00 00 00 andeq      r0, r0, r0
000077B0: 00 00 00 00 andeq      r0, r0, r0
000077B4: 00 00 00 00 andeq      r0, r0, r0
000077B8: 00 00 00 00 andeq      r0, r0, r0
000077BC: 00 00 00 00 andeq      r0, r0, r0
000077C0: 00 00 00 00 andeq      r0, r0, r0
000077C4: 00 00 00 00 andeq      r0, r0, r0
000077C8: 00 00 00 00 andeq      r0, r0, r0
000077CC: 00 00 00 00 andeq      r0, r0, r0
000077D0: 00 00 00 00 andeq      r0, r0, r0
000077D4: 00 00 00 00 andeq      r0, r0, r0
000077D8: 00 00 00 00 andeq      r0, r0, r0
000077DC: 00 00 00 00 andeq      r0, r0, r0
000077E0: 00 00 00 00 andeq      r0, r0, r0
000077E4: 00 00 00 00 andeq      r0, r0, r0
000077E8: 00 00 00 00 andeq      r0, r0, r0
000077EC: 00 00 00 00 andeq      r0, r0, r0
000077F0: 00 00 00 00 andeq      r0, r0, r0
000077F4: 00 00 00 00 andeq      r0, r0, r0
000077F8: 00 00 00 00 andeq      r0, r0, r0
000077FC: 00 00 00 00 andeq      r0, r0, r0
00007800: 00 00 00 00 andeq      r0, r0, r0
00007804: 00 00 00 00 andeq      r0, r0, r0
00007808: 00 00 00 00 andeq      r0, r0, r0
0000780C: 00 00 00 00 andeq      r0, r0, r0
00007810: 00 00 00 00 andeq      r0, r0, r0
00007814: 00 00 00 00 andeq      r0, r0, r0
00007818: 00 00 00 00 andeq      r0, r0, r0
0000781C: 00 00 00 00 andeq      r0, r0, r0
00007820: 00 00 00 00 andeq      r0, r0, r0
00007824: 00 00 00 00 andeq      r0, r0, r0
00007828: 00 00 00 00 andeq      r0, r0, r0
0000782C: 00 00 00 00 andeq      r0, r0, r0
00007830: 00 00 00 00 andeq      r0, r0, r0
00007834: 00 00 00 00 andeq      r0, r0, r0
00007838: 00 00 00 00 andeq      r0, r0, r0
0000783C: 00 00 00 00 andeq      r0, r0, r0
00007840: 00 00 00 00 andeq      r0, r0, r0
00007844: 00 00 00 00 andeq      r0, r0, r0
00007848: 00 00 00 00 andeq      r0, r0, r0
0000784C: 00 00 00 00 andeq      r0, r0, r0
00007850: 00 00 00 00 andeq      r0, r0, r0
00007854: 00 00 00 00 andeq      r0, r0, r0
00007858: 00 00 00 00 andeq      r0, r0, r0
0000785C: 00 00 00 00 andeq      r0, r0, r0
00007860: 00 00 00 00 andeq      r0, r0, r0
00007864: 00 00 00 00 andeq      r0, r0, r0
00007868: 00 00 00 00 andeq      r0, r0, r0
0000786C: 00 00 00 00 andeq      r0, r0, r0
00007870: 00 00 00 00 andeq      r0, r0, r0
00007874: 00 00 00 00 andeq      r0, r0, r0
00007878: 00 00 00 00 andeq      r0, r0, r0
0000787C: 00 00 00 00 andeq      r0, r0, r0
00007880: 00 00 00 00 andeq      r0, r0, r0
00007884: 00 00 00 00 andeq      r0, r0, r0
00007888: 00 00 00 00 andeq      r0, r0, r0
0000788C: 00 00 00 00 andeq      r0, r0, r0
00007890: 00 00 00 00 andeq      r0, r0, r0
00007894: 00 00 00 00 andeq      r0, r0, r0
00007898: 00 00 00 00 andeq      r0, r0, r0
0000789C: 00 00 00 00 andeq      r0, r0, r0
000078A0: 00 00 00 00 andeq      r0, r0, r0
000078A4: 00 00 00 00 andeq      r0, r0, r0
000078A8: 00 00 00 00 andeq      r0, r0, r0
000078AC: 00 00 00 00 andeq      r0, r0, r0
000078B0: 00 00 00 00 andeq      r0, r0, r0
000078B4: 00 00 00 00 andeq      r0, r0, r0
000078B8: 00 00 00 00 andeq      r0, r0, r0
000078BC: 00 00 00 00 andeq      r0, r0, r0
000078C0: 00 00 00 00 andeq      r0, r0, r0
000078C4: 00 00 00 00 andeq      r0, r0, r0
000078C8: 00 00 00 00 andeq      r0, r0, r0
000078CC: 00 00 00 00 andeq      r0, r0, r0
000078D0: 00 00 00 00 andeq      r0, r0, r0
000078D4: 00 00 00 00 andeq      r0, r0, r0
000078D8: 00 00 00 00 andeq      r0, r0, r0
000078DC: 00 00 00 00 andeq      r0, r0, r0
000078E0: 00 00 00 00 andeq      r0, r0, r0
000078E4: 00 00 00 00 andeq      r0, r0, r0
000078E8: 00 00 00 00 andeq      r0, r0, r0
000078EC: 00 00 00 00 andeq      r0, r0, r0
000078F0: 00 00 00 00 andeq      r0, r0, r0
000078F4: 00 00 00 00 andeq      r0, r0, r0
000078F8: 00 00 00 00 andeq      r0, r0, r0
000078FC: 00 00 00 00 andeq      r0, r0, r0
00007900: 00 00 00 00 andeq      r0, r0, r0
00007904: 00 00 00 00 andeq      r0, r0, r0
00007908: 00 00 00 00 andeq      r0, r0, r0
0000790C: 00 00 00 00 andeq      r0, r0, r0
00007910: 00 00 00 00 andeq      r0, r0, r0
00007914: 00 00 00 00 andeq      r0, r0, r0
00007918: 00 00 00 00 andeq      r0, r0, r0
0000791C: 00 00 00 00 andeq      r0, r0, r0
00007920: 00 00 00 00 andeq      r0, r0, r0
00007924: 00 00 00 00 andeq      r0, r0, r0
00007928: 00 00 00 00 andeq      r0, r0, r0
0000792C: 00 00 00 00 andeq      r0, r0, r0
00007930: 00 00 00 00 andeq      r0, r0, r0
00007934: 00 00 00 00 andeq      r0, r0, r0
00007938: 00 00 00 00 andeq      r0, r0, r0
0000793C: 00 00 00 00 andeq      r0, r0, r0
00007940: 00 00 00 00 andeq      r0, r0, r0
00007944: 00 00 00 00 andeq      r0, r0, r0
00007948: 00 00 00 00 andeq      r0, r0, r0
0000794C: 00 00 00 00 andeq      r0, r0, r0
00007950: 00 00 00 00 andeq      r0, r0, r0
00007954: 00 00 00 00 andeq      r0, r0, r0
00007958: 00 00 00 00 andeq      r0, r0, r0
0000795C: 00 00 00 00 andeq      r0, r0, r0
00007960: 00 00 00 00 andeq      r0, r0, r0
00007964: 00 00 00 00 andeq      r0, r0, r0
00007968: 00 00 00 00 andeq      r0, r0, r0
0000796C: 00 00 00 00 andeq      r0, r0, r0
00007970: 00 00 00 00 andeq      r0, r0, r0
00007974: 00 00 00 00 andeq      r0, r0, r0
00007978: 00 00 00 00 andeq      r0, r0, r0
0000797C: 00 00 00 00 andeq      r0, r0, r0
00007980: 00 00 00 00 andeq      r0, r0, r0
00007984: 00 00 00 00 andeq      r0, r0, r0
00007988: 00 00 00 00 andeq      r0, r0, r0
0000798C: 00 00 00 00 andeq      r0, r0, r0
00007990: 00 00 00 00 andeq      r0, r0, r0
00007994: 00 00 00 00 andeq      r0, r0, r0
00007998: 00 00 00 00 andeq      r0, r0, r0
0000799C: 00 00 00 00 andeq      r0, r0, r0
000079A0: 00 00 00 00 andeq      r0, r0, r0
000079A4: 00 00 00 00 andeq      r0, r0, r0
000079A8: 00 00 00 00 andeq      r0, r0, r0
000079AC: 00 00 00 00 andeq      r0, r0, r0
000079B0: 00 00 00 00 andeq      r0, r0, r0
000079B4: 00 00 00 00 andeq      r0, r0, r0
000079B8: 00 00 00 00 andeq      r0, r0, r0
000079BC: 00 00 00 00 andeq      r0, r0, r0
000079C0: 00 00 00 00 andeq      r0, r0, r0
000079C4: 00 00 00 00 andeq      r0, r0, r0
000079C8: 00 00 00 00 andeq      r0, r0, r0
000079CC: 00 00 00 00 andeq      r0, r0, r0
000079D0: 00 00 00 00 andeq      r0, r0, r0
000079D4: 00 00 00 00 andeq      r0, r0, r0
000079D8: 00 00 00 00 andeq      r0, r0, r0
000079DC: 00 00 00 00 andeq      r0, r0, r0
000079E0: 00 00 00 00 andeq      r0, r0, r0
000079E4: 00 00 00 00 andeq      r0, r0, r0
000079E8: 00 00 00 00 andeq      r0, r0, r0
000079EC: 00 00 00 00 andeq      r0, r0, r0
000079F0: 00 00 00 00 andeq      r0, r0, r0
000079F4: 00 00 00 00 andeq      r0, r0, r0
000079F8: 00 00 00 00 andeq      r0, r0, r0
000079FC: 00 00 00 00 andeq      r0, r0, r0
00007A00: 00 00 00 00 andeq      r0, r0, r0
00007A04: 00 00 00 00 andeq      r0, r0, r0
00007A08: 00 00 00 00 andeq      r0, r0, r0
00007A0C: 00 00 00 00 andeq      r0, r0, r0
00007A10: 00 00 00 00 andeq      r0, r0, r0
00007A14: 00 00 00 00 andeq      r0, r0, r0
00007A18: 00 00 00 00 andeq      r0, r0, r0
00007A1C: 00 00 00 00 andeq      r0, r0, r0
00007A20: 00 00 00 00 andeq      r0, r0, r0
00007A24: 00 00 00 00 andeq      r0, r0, r0
00007A28: 00 00 00 00 andeq      r0, r0, r0
00007A2C: 00 00 00 00 andeq      r0, r0, r0
00007A30: 00 00 00 00 andeq      r0, r0, r0
00007A34: 00 00 00 00 andeq      r0, r0, r0
00007A38: 00 00 00 00 andeq      r0, r0, r0
00007A3C: 00 00 00 00 andeq      r0, r0, r0
00007A40: 00 00 00 00 andeq      r0, r0, r0
00007A44: 00 00 00 00 andeq      r0, r0, r0
00007A48: 00 00 00 00 andeq      r0, r0, r0
00007A4C: 00 00 00 00 andeq      r0, r0, r0
00007A50: 00 00 00 00 andeq      r0, r0, r0
00007A54: 00 00 00 00 andeq      r0, r0, r0
00007A58: 00 00 00 00 andeq      r0, r0, r0
00007A5C: 00 00 00 00 andeq      r0, r0, r0
00007A60: 00 00 00 00 andeq      r0, r0, r0
00007A64: 00 00 00 00 andeq      r0, r0, r0
00007A68: 00 00 00 00 andeq      r0, r0, r0
00007A6C: 00 00 00 00 andeq      r0, r0, r0
00007A70: 00 00 00 00 andeq      r0, r0, r0
00007A74: 00 00 00 00 andeq      r0, r0, r0
00007A78: 00 00 00 00 andeq      r0, r0, r0
00007A7C: 00 00 00 00 andeq      r0, r0, r0
00007A80: 00 00 00 00 andeq      r0, r0, r0
00007A84: 00 00 00 00 andeq      r0, r0, r0
00007A88: 00 00 00 00 andeq      r0, r0, r0
00007A8C: 00 00 00 00 andeq      r0, r0, r0
00007A90: 00 00 00 00 andeq      r0, r0, r0
00007A94: 00 00 00 00 andeq      r0, r0, r0
00007A98: 00 00 00 00 andeq      r0, r0, r0
00007A9C: 00 00 00 00 andeq      r0, r0, r0
00007AA0: 00 00 00 00 andeq      r0, r0, r0
00007AA4: 00 00 00 00 andeq      r0, r0, r0
00007AA8: 00 00 00 00 andeq      r0, r0, r0
00007AAC: 00 00 00 00 andeq      r0, r0, r0
00007AB0: 00 00 00 00 andeq      r0, r0, r0
00007AB4: 00 00 00 00 andeq      r0, r0, r0
00007AB8: 00 00 00 00 andeq      r0, r0, r0
00007ABC: 00 00 00 00 andeq      r0, r0, r0
00007AC0: 00 00 00 00 andeq      r0, r0, r0
00007AC4: 00 00 00 00 andeq      r0, r0, r0
00007AC8: 00 00 00 00 andeq      r0, r0, r0
00007ACC: 00 00 00 00 andeq      r0, r0, r0
00007AD0: 00 00 00 00 andeq      r0, r0, r0
00007AD4: 00 00 00 00 andeq      r0, r0, r0
00007AD8: 00 00 00 00 andeq      r0, r0, r0
00007ADC: 00 00 00 00 andeq      r0, r0, r0
00007AE0: 00 00 00 00 andeq      r0, r0, r0
00007AE4: 00 00 00 00 andeq      r0, r0, r0
00007AE8: 00 00 00 00 andeq      r0, r0, r0
00007AEC: 00 00 00 00 andeq      r0, r0, r0
00007AF0: 00 00 00 00 andeq      r0, r0, r0
00007AF4: 00 00 00 00 andeq      r0, r0, r0
00007AF8: 00 00 00 00 andeq      r0, r0, r0
00007AFC: 00 00 00 00 andeq      r0, r0, r0
00007B00: 00 00 00 00 andeq      r0, r0, r0
00007B04: 00 00 00 00 andeq      r0, r0, r0
00007B08: 00 00 00 00 andeq      r0, r0, r0
00007B0C: 00 00 00 00 andeq      r0, r0, r0
00007B10: 00 00 00 00 andeq      r0, r0, r0
00007B14: 00 00 00 00 andeq      r0, r0, r0
00007B18: 00 00 00 00 andeq      r0, r0, r0
00007B1C: 00 00 00 00 andeq      r0, r0, r0
00007B20: 00 00 00 00 andeq      r0, r0, r0
00007B24: 00 00 00 00 andeq      r0, r0, r0
00007B28: 00 00 00 00 andeq      r0, r0, r0
00007B2C: 00 00 00 00 andeq      r0, r0, r0
00007B30: 00 00 00 00 andeq      r0, r0, r0
00007B34: 00 00 00 00 andeq      r0, r0, r0
00007B38: 00 00 00 00 andeq      r0, r0, r0
00007B3C: 00 00 00 00 andeq      r0, r0, r0
00007B40: 00 00 00 00 andeq      r0, r0, r0
00007B44: 00 00 00 00 andeq      r0, r0, r0
00007B48: 00 00 00 00 andeq      r0, r0, r0
00007B4C: 00 00 00 00 andeq      r0, r0, r0
00007B50: 00 00 00 00 andeq      r0, r0, r0
00007B54: 00 00 00 00 andeq      r0, r0, r0
00007B58: 00 00 00 00 andeq      r0, r0, r0
00007B5C: 00 00 00 00 andeq      r0, r0, r0
00007B60: 00 00 00 00 andeq      r0, r0, r0
00007B64: 00 00 00 00 andeq      r0, r0, r0
00007B68: 00 00 00 00 andeq      r0, r0, r0
00007B6C: 00 00 00 00 andeq      r0, r0, r0
00007B70: 00 00 00 00 andeq      r0, r0, r0
00007B74: 00 00 00 00 andeq      r0, r0, r0
00007B78: 00 00 00 00 andeq      r0, r0, r0
00007B7C: 00 00 00 00 andeq      r0, r0, r0
00007B80: 00 00 00 00 andeq      r0, r0, r0
00007B84: 00 00 00 00 andeq      r0, r0, r0
00007B88: 00 00 00 00 andeq      r0, r0, r0
00007B8C: 00 00 00 00 andeq      r0, r0, r0
00007B90: 00 00 00 00 andeq      r0, r0, r0
00007B94: 00 00 00 00 andeq      r0, r0, r0
00007B98: 00 00 00 00 andeq      r0, r0, r0
00007B9C: 00 00 00 00 andeq      r0, r0, r0
00007BA0: 00 00 00 00 andeq      r0, r0, r0
00007BA4: 00 00 00 00 andeq      r0, r0, r0
00007BA8: 00 00 00 00 andeq      r0, r0, r0
00007BAC: 00 00 00 00 andeq      r0, r0, r0
00007BB0: 00 00 00 00 andeq      r0, r0, r0
00007BB4: 00 00 00 00 andeq      r0, r0, r0
00007BB8: 00 00 00 00 andeq      r0, r0, r0
00007BBC: 00 00 00 00 andeq      r0, r0, r0
00007BC0: 00 00 00 00 andeq      r0, r0, r0
00007BC4: 00 00 00 00 andeq      r0, r0, r0
00007BC8: 00 00 00 00 andeq      r0, r0, r0
00007BCC: 00 00 00 00 andeq      r0, r0, r0
00007BD0: 00 00 00 00 andeq      r0, r0, r0
00007BD4: 00 00 00 00 andeq      r0, r0, r0
00007BD8: 00 00 00 00 andeq      r0, r0, r0
00007BDC: 00 00 00 00 andeq      r0, r0, r0
00007BE0: 00 00 00 00 andeq      r0, r0, r0
00007BE4: 00 00 00 00 andeq      r0, r0, r0
00007BE8: 00 00 00 00 andeq      r0, r0, r0
00007BEC: 00 00 00 00 andeq      r0, r0, r0
00007BF0: 00 00 00 00 andeq      r0, r0, r0
00007BF4: 00 00 00 00 andeq      r0, r0, r0
00007BF8: 00 00 00 00 andeq      r0, r0, r0
00007BFC: 00 00 00 00 andeq      r0, r0, r0
00007C00: 00 00 00 00 andeq      r0, r0, r0
00007C04: 00 00 00 00 andeq      r0, r0, r0
00007C08: 00 00 00 00 andeq      r0, r0, r0
00007C0C: 00 00 00 00 andeq      r0, r0, r0
00007C10: 00 00 00 00 andeq      r0, r0, r0
00007C14: 00 00 00 00 andeq      r0, r0, r0
00007C18: 00 00 00 00 andeq      r0, r0, r0
00007C1C: 00 00 00 00 andeq      r0, r0, r0
00007C20: 00 00 00 00 andeq      r0, r0, r0
00007C24: 00 00 00 00 andeq      r0, r0, r0
00007C28: 00 00 00 00 andeq      r0, r0, r0
00007C2C: 00 00 00 00 andeq      r0, r0, r0
00007C30: 00 00 00 00 andeq      r0, r0, r0
00007C34: 00 00 00 00 andeq      r0, r0, r0
00007C38: 00 00 00 00 andeq      r0, r0, r0
00007C3C: 00 00 00 00 andeq      r0, r0, r0
00007C40: 00 00 00 00 andeq      r0, r0, r0
00007C44: 00 00 00 00 andeq      r0, r0, r0
00007C48: 00 00 00 00 andeq      r0, r0, r0
00007C4C: 00 00 00 00 andeq      r0, r0, r0
00007C50: 00 00 00 00 andeq      r0, r0, r0
00007C54: 00 00 00 00 andeq      r0, r0, r0
00007C58: 00 00 00 00 andeq      r0, r0, r0
00007C5C: 00 00 00 00 andeq      r0, r0, r0
00007C60: 00 00 00 00 andeq      r0, r0, r0
00007C64: 00 00 00 00 andeq      r0, r0, r0
00007C68: 00 00 00 00 andeq      r0, r0, r0
00007C6C: 00 00 00 00 andeq      r0, r0, r0
00007C70: 00 00 00 00 andeq      r0, r0, r0
00007C74: 00 00 00 00 andeq      r0, r0, r0
00007C78: 00 00 00 00 andeq      r0, r0, r0
00007C7C: 00 00 00 00 andeq      r0, r0, r0
00007C80: 00 00 00 00 andeq      r0, r0, r0
00007C84: 00 00 00 00 andeq      r0, r0, r0
00007C88: 00 00 00 00 andeq      r0, r0, r0
00007C8C: 00 00 00 00 andeq      r0, r0, r0
00007C90: 00 00 00 00 andeq      r0, r0, r0
00007C94: 00 00 00 00 andeq      r0, r0, r0
00007C98: 00 00 00 00 andeq      r0, r0, r0
00007C9C: 00 00 00 00 andeq      r0, r0, r0
00007CA0: 00 00 00 00 andeq      r0, r0, r0
00007CA4: 00 00 00 00 andeq      r0, r0, r0
00007CA8: 00 00 00 00 andeq      r0, r0, r0
00007CAC: 00 00 00 00 andeq      r0, r0, r0
00007CB0: 00 00 00 00 andeq      r0, r0, r0
00007CB4: 00 00 00 00 andeq      r0, r0, r0
00007CB8: 00 00 00 00 andeq      r0, r0, r0
00007CBC: 00 00 00 00 andeq      r0, r0, r0
00007CC0: 00 00 00 00 andeq      r0, r0, r0
00007CC4: 00 00 00 00 andeq      r0, r0, r0
00007CC8: 00 00 00 00 andeq      r0, r0, r0
00007CCC: 00 00 00 00 andeq      r0, r0, r0
00007CD0: 00 00 00 00 andeq      r0, r0, r0
00007CD4: 00 00 00 00 andeq      r0, r0, r0
00007CD8: 00 00 00 00 andeq      r0, r0, r0
00007CDC: 00 00 00 00 andeq      r0, r0, r0
00007CE0: 00 00 00 00 andeq      r0, r0, r0
00007CE4: 00 00 00 00 andeq      r0, r0, r0
00007CE8: 00 00 00 00 andeq      r0, r0, r0
00007CEC: 00 00 00 00 andeq      r0, r0, r0
00007CF0: 00 00 00 00 andeq      r0, r0, r0
00007CF4: 00 00 00 00 andeq      r0, r0, r0
00007CF8: 00 00 00 00 andeq      r0, r0, r0
00007CFC: 00 00 00 00 andeq      r0, r0, r0
00007D00: 00 00 00 00 andeq      r0, r0, r0
00007D04: 00 00 00 00 andeq      r0, r0, r0
00007D08: 00 00 00 00 andeq      r0, r0, r0
00007D0C: 00 00 00 00 andeq      r0, r0, r0
00007D10: 00 00 00 00 andeq      r0, r0, r0
00007D14: 00 00 00 00 andeq      r0, r0, r0
00007D18: 00 00 00 00 andeq      r0, r0, r0
00007D1C: 00 00 00 00 andeq      r0, r0, r0
00007D20: 00 00 00 00 andeq      r0, r0, r0
00007D24: 00 00 00 00 andeq      r0, r0, r0
00007D28: 00 00 00 00 andeq      r0, r0, r0
00007D2C: 00 00 00 00 andeq      r0, r0, r0
00007D30: 00 00 00 00 andeq      r0, r0, r0
00007D34: 00 00 00 00 andeq      r0, r0, r0
00007D38: 00 00 00 00 andeq      r0, r0, r0
00007D3C: 00 00 00 00 andeq      r0, r0, r0
00007D40: 00 00 00 00 andeq      r0, r0, r0
00007D44: 00 00 00 00 andeq      r0, r0, r0
00007D48: 00 00 00 00 andeq      r0, r0, r0
00007D4C: 00 00 00 00 andeq      r0, r0, r0
00007D50: 00 00 00 00 andeq      r0, r0, r0
00007D54: 00 00 00 00 andeq      r0, r0, r0
00007D58: 00 00 00 00 andeq      r0, r0, r0
00007D5C: 00 00 00 00 andeq      r0, r0, r0
00007D60: 00 00 00 00 andeq      r0, r0, r0
00007D64: 00 00 00 00 andeq      r0, r0, r0
00007D68: 00 00 00 00 andeq      r0, r0, r0
00007D6C: 00 00 00 00 andeq      r0, r0, r0
00007D70: 00 00 00 00 andeq      r0, r0, r0
00007D74: 00 00 00 00 andeq      r0, r0, r0
00007D78: 00 00 00 00 andeq      r0, r0, r0
00007D7C: 00 00 00 00 andeq      r0, r0, r0
00007D80: 00 00 00 00 andeq      r0, r0, r0
00007D84: 00 00 00 00 andeq      r0, r0, r0
00007D88: 00 00 00 00 andeq      r0, r0, r0
00007D8C: 00 00 00 00 andeq      r0, r0, r0
00007D90: 00 00 00 00 andeq      r0, r0, r0
00007D94: 00 00 00 00 andeq      r0, r0, r0
00007D98: 00 00 00 00 andeq      r0, r0, r0
00007D9C: 00 00 00 00 andeq      r0, r0, r0
00007DA0: 00 00 00 00 andeq      r0, r0, r0
00007DA4: 00 00 00 00 andeq      r0, r0, r0
00007DA8: 00 00 00 00 andeq      r0, r0, r0
00007DAC: 00 00 00 00 andeq      r0, r0, r0
00007DB0: 00 00 00 00 andeq      r0, r0, r0
00007DB4: 00 00 00 00 andeq      r0, r0, r0
00007DB8: 00 00 00 00 andeq      r0, r0, r0
00007DBC: 00 00 00 00 andeq      r0, r0, r0
00007DC0: 00 00 00 00 andeq      r0, r0, r0
00007DC4: 00 00 00 00 andeq      r0, r0, r0
00007DC8: 00 00 00 00 andeq      r0, r0, r0
00007DCC: 00 00 00 00 andeq      r0, r0, r0
00007DD0: 00 00 00 00 andeq      r0, r0, r0
00007DD4: 00 00 00 00 andeq      r0, r0, r0
00007DD8: 00 00 00 00 andeq      r0, r0, r0
00007DDC: 00 00 00 00 andeq      r0, r0, r0
00007DE0: 00 00 00 00 andeq      r0, r0, r0
00007DE4: 00 00 00 00 andeq      r0, r0, r0
00007DE8: 00 00 00 00 andeq      r0, r0, r0
00007DEC: 00 00 00 00 andeq      r0, r0, r0
00007DF0: 00 00 00 00 andeq      r0, r0, r0
00007DF4: 00 00 00 00 andeq      r0, r0, r0
00007DF8: 00 00 00 00 andeq      r0, r0, r0
00007DFC: 00 00 00 00 andeq      r0, r0, r0
00007E00: 00 00 00 00 andeq      r0, r0, r0
00007E04: 00 00 00 00 andeq      r0, r0, r0
00007E08: 00 00 00 00 andeq      r0, r0, r0
00007E0C: 00 00 00 00 andeq      r0, r0, r0
00007E10: 00 00 00 00 andeq      r0, r0, r0
00007E14: 00 00 00 00 andeq      r0, r0, r0
00007E18: 00 00 00 00 andeq      r0, r0, r0
00007E1C: 00 00 00 00 andeq      r0, r0, r0
00007E20: 00 00 00 00 andeq      r0, r0, r0
00007E24: 00 00 00 00 andeq      r0, r0, r0
00007E28: 00 00 00 00 andeq      r0, r0, r0
00007E2C: 00 00 00 00 andeq      r0, r0, r0
00007E30: 00 00 00 00 andeq      r0, r0, r0
00007E34: 00 00 00 00 andeq      r0, r0, r0
00007E38: 00 00 00 00 andeq      r0, r0, r0
00007E3C: 00 00 00 00 andeq      r0, r0, r0
00007E40: 00 00 00 00 andeq      r0, r0, r0
00007E44: 00 00 00 00 andeq      r0, r0, r0
00007E48: 00 00 00 00 andeq      r0, r0, r0
00007E4C: 00 00 00 00 andeq      r0, r0, r0
00007E50: 00 00 00 00 andeq      r0, r0, r0
00007E54: 00 00 00 00 andeq      r0, r0, r0
00007E58: 00 00 00 00 andeq      r0, r0, r0
00007E5C: 00 00 00 00 andeq      r0, r0, r0
00007E60: 00 00 00 00 andeq      r0, r0, r0
00007E64: 00 00 00 00 andeq      r0, r0, r0
00007E68: 00 00 00 00 andeq      r0, r0, r0
00007E6C: 00 00 00 00 andeq      r0, r0, r0
00007E70: 00 00 00 00 andeq      r0, r0, r0
00007E74: 00 00 00 00 andeq      r0, r0, r0
00007E78: 00 00 00 00 andeq      r0, r0, r0
00007E7C: 00 00 00 00 andeq      r0, r0, r0
00007E80: 00 00 00 00 andeq      r0, r0, r0
00007E84: 00 00 00 00 andeq      r0, r0, r0
00007E88: 00 00 00 00 andeq      r0, r0, r0
00007E8C: 00 00 00 00 andeq      r0, r0, r0
00007E90: 00 00 00 00 andeq      r0, r0, r0
00007E94: 00 00 00 00 andeq      r0, r0, r0
00007E98: 00 00 00 00 andeq      r0, r0, r0
00007E9C: 00 00 00 00 andeq      r0, r0, r0
00007EA0: 00 00 00 00 andeq      r0, r0, r0
00007EA4: 00 00 00 00 andeq      r0, r0, r0
00007EA8: 00 00 00 00 andeq      r0, r0, r0
00007EAC: 00 00 00 00 andeq      r0, r0, r0
00007EB0: 00 00 00 00 andeq      r0, r0, r0
00007EB4: 00 00 00 00 andeq      r0, r0, r0
00007EB8: 00 00 00 00 andeq      r0, r0, r0
00007EBC: 00 00 00 00 andeq      r0, r0, r0
00007EC0: 00 00 00 00 andeq      r0, r0, r0
00007EC4: 00 00 00 00 andeq      r0, r0, r0
00007EC8: 00 00 00 00 andeq      r0, r0, r0
00007ECC: 00 00 00 00 andeq      r0, r0, r0
00007ED0: 00 00 00 00 andeq      r0, r0, r0
00007ED4: 00 00 00 00 andeq      r0, r0, r0
00007ED8: 00 00 00 00 andeq      r0, r0, r0
00007EDC: 00 00 00 00 andeq      r0, r0, r0
00007EE0: 00 00 00 00 andeq      r0, r0, r0
00007EE4: 00 00 00 00 andeq      r0, r0, r0
00007EE8: 00 00 00 00 andeq      r0, r0, r0
00007EEC: 00 00 00 00 andeq      r0, r0, r0
00007EF0: 00 00 00 00 andeq      r0, r0, r0
00007EF4: 00 00 00 00 andeq      r0, r0, r0
00007EF8: 00 00 00 00 andeq      r0, r0, r0
00007EFC: 00 00 00 00 andeq      r0, r0, r0
00007F00: 00 00 00 00 andeq      r0, r0, r0
00007F04: 00 00 00 00 andeq      r0, r0, r0
00007F08: 00 00 00 00 andeq      r0, r0, r0
00007F0C: 00 00 00 00 andeq      r0, r0, r0
00007F10: 00 00 00 00 andeq      r0, r0, r0
00007F14: 00 00 00 00 andeq      r0, r0, r0
00007F18: 00 00 00 00 andeq      r0, r0, r0
00007F1C: 00 00 00 00 andeq      r0, r0, r0
00007F20: 00 00 00 00 andeq      r0, r0, r0
00007F24: 00 00 00 00 andeq      r0, r0, r0
00007F28: 00 00 00 00 andeq      r0, r0, r0
00007F2C: 00 00 00 00 andeq      r0, r0, r0
00007F30: 00 00 00 00 andeq      r0, r0, r0
00007F34: 00 00 00 00 andeq      r0, r0, r0
00007F38: 00 00 00 00 andeq      r0, r0, r0
00007F3C: 00 00 00 00 andeq      r0, r0, r0
00007F40: 00 00 00 00 andeq      r0, r0, r0
00007F44: 00 00 00 00 andeq      r0, r0, r0
00007F48: 00 00 00 00 andeq      r0, r0, r0
00007F4C: 00 00 00 00 andeq      r0, r0, r0
00007F50: 00 00 00 00 andeq      r0, r0, r0
00007F54: 00 00 00 00 andeq      r0, r0, r0
00007F58: 00 00 00 00 andeq      r0, r0, r0
00007F5C: 00 00 00 00 andeq      r0, r0, r0
00007F60: 00 00 00 00 andeq      r0, r0, r0
00007F64: 00 00 00 00 andeq      r0, r0, r0
00007F68: 00 00 00 00 andeq      r0, r0, r0
00007F6C: 00 00 00 00 andeq      r0, r0, r0
00007F70: 00 00 00 00 andeq      r0, r0, r0
00007F74: 00 00 00 00 andeq      r0, r0, r0
00007F78: 00 00 00 00 andeq      r0, r0, r0
00007F7C: 00 00 00 00 andeq      r0, r0, r0
00007F80: 00 00 00 00 andeq      r0, r0, r0
00007F84: 00 00 00 00 andeq      r0, r0, r0
00007F88: 00 00 00 00 andeq      r0, r0, r0
00007F8C: 00 00 00 00 andeq      r0, r0, r0
00007F90: 00 00 00 00 andeq      r0, r0, r0
00007F94: 00 00 00 00 andeq      r0, r0, r0
00007F98: 00 00 00 00 andeq      r0, r0, r0
00007F9C: 00 00 00 00 andeq      r0, r0, r0
00007FA0: 00 00 00 00 andeq      r0, r0, r0
00007FA4: 00 00 00 00 andeq      r0, r0, r0
00007FA8: 00 00 00 00 andeq      r0, r0, r0
00007FAC: 00 00 00 00 andeq      r0, r0, r0
00007FB0: 00 00 00 00 andeq      r0, r0, r0
00007FB4: 00 00 00 00 andeq      r0, r0, r0
00007FB8: 00 00 00 00 andeq      r0, r0, r0
00007FBC: 00 00 00 00 andeq      r0, r0, r0
00007FC0: 00 00 00 00 andeq      r0, r0, r0
00007FC4: 00 00 00 00 andeq      r0, r0, r0
00007FC8: 00 00 00 00 andeq      r0, r0, r0
00007FCC: 00 00 00 00 andeq      r0, r0, r0
00007FD0: 00 00 00 00 andeq      r0, r0, r0
00007FD4: 00 00 00 00 andeq      r0, r0, r0
00007FD8: 00 00 00 00 andeq      r0, r0, r0
00007FDC: 00 00 00 00 andeq      r0, r0, r0
00007FE0: 00 00 00 00 andeq      r0, r0, r0
00007FE4: 00 00 00 00 andeq      r0, r0, r0
00007FE8: 00 00 00 00 andeq      r0, r0, r0
00007FEC: 00 00 00 00 andeq      r0, r0, r0
00007FF0: 00 00 00 00 andeq      r0, r0, r0
00007FF4: 00 00 00 00 andeq      r0, r0, r0
00007FF8: 00 00 00 00 andeq      r0, r0, r0
00007FFC: 00 00 00 00 andeq      r0, r0, r0
