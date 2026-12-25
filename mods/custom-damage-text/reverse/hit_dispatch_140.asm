00170968: f0412de9 push     {r4, r5, r6, r7, r8, lr}
0017096C: 10d04de2 sub      sp, sp, #0x10
00170970: 0250a0e1 mov      r5, r2
00170974: 0070a0e1 mov      r7, r0
00170978: 0380a0e1 mov      r8, r3
0017097C: 0160a0e1 mov      r6, r1
00170980: 0500a0e1 mov      r0, r5
00170984: 4742fceb bl       #0x812a8
00170988: 30109de5 ldr      r1, [sp, #0x30]
0017098C: 2c209de5 ldr      r2, [sp, #0x2c]
00170990: 28309de5 ldr      r3, [sp, #0x28]
00170994: 010050e3 cmp      r0, #1
00170998: 0a00001a bne      #0x1709c8
0017099C: 3a00d6e5 ldrb     r0, [r6, #0x3a]
001709A0: 084040e2 sub      r4, r0, #8
001709A4: 020054e3 cmp      r4, #2
001709A8: 0600003a blo      #0x1709c8
001709AC: 450050e3 cmp      r0, #0x45
001709B0: 0400000a beq      #0x1709c8
001709B4: 4100d6e5 ldrb     r0, [r6, #0x41]
001709B8: 010010e3 tst      r0, #1
001709BC: 4900d605 ldrbeq   r0, [r6, #0x49]
001709C0: 04001003 tsteq    r0, #4
001709C4: 3a00000a beq      #0x170ab4
001709C8: 6d00d6e5 ldrb     r0, [r6, #0x6d]
001709CC: 040050e3 cmp      r0, #4
001709D0: 0c00000a beq      #0x170a08
001709D4: 020050e3 cmp      r0, #2
001709D8: 1100000a beq      #0x170a24
001709DC: 010050e3 cmp      r0, #1
001709E0: 1600001a bne      #0x170a40
001709E4: 1000d6e5 ldrb     r0, [r6, #0x10]
001709E8: 000050e3 cmp      r0, #0
001709EC: 1d00000a beq      #0x170a68
001709F0: 6e00d6e5 ldrb     r0, [r6, #0x6e]
001709F4: 000050e3 cmp      r0, #0
001709F8: 10d08d12 addne    sp, sp, #0x10
001709FC: f081bd18 popne    {r4, r5, r6, r7, r8, pc}
00170A00: 700086e2 add      r0, r6, #0x70
00170A04: 180000ea b        #0x170a6c
00170A08: 0700a0e1 mov      r0, r7
00170A0C: 0610a0e1 mov      r1, r6
00170A10: 0520a0e1 mov      r2, r5
00170A14: 0830a0e1 mov      r3, r8
00170A18: 10d08de2 add      sp, sp, #0x10
00170A1C: f041bde8 pop      {r4, r5, r6, r7, r8, lr}
00170A20: 791000ea b        #0x174c0c
00170A24: 0700a0e1 mov      r0, r7
00170A28: 0610a0e1 mov      r1, r6
00170A2C: 0520a0e1 mov      r2, r5
00170A30: 0830a0e1 mov      r3, r8
00170A34: 10d08de2 add      sp, sp, #0x10
00170A38: f041bde8 pop      {r4, r5, r6, r7, r8, lr}
00170A3C: 6b0800ea b        #0x172bf0
00170A40: 00308de5 str      r3, [sp]
00170A44: 04208de5 str      r2, [sp, #4]
00170A48: 08108de5 str      r1, [sp, #8]
00170A4C: 0700a0e1 mov      r0, r7
00170A50: 0610a0e1 mov      r1, r6
00170A54: 0520a0e1 mov      r2, r5
00170A58: 0830a0e1 mov      r3, r8
00170A5C: 3b0200eb bl       #0x171350
00170A60: 10d08de2 add      sp, sp, #0x10
00170A64: f081bde8 pop      {r4, r5, r6, r7, r8, pc}
00170A68: 0c0086e2 add      r0, r6, #0xc
00170A6C: 000090e5 ldr      r0, [r0]
00170A70: 202f04eb bl       #0x27c6f8
00170A74: 010050e3 cmp      r0, #1
00170A78: 0600001a bne      #0x170a98
00170A7C: 0700a0e1 mov      r0, r7
00170A80: 0610a0e1 mov      r1, r6
00170A84: 0520a0e1 mov      r2, r5
00170A88: 0830a0e1 mov      r3, r8
00170A8C: 10d08de2 add      sp, sp, #0x10
00170A90: f041bde8 pop      {r4, r5, r6, r7, r8, lr}
00170A94: e20b00ea b        #0x173a24
00170A98: 0700a0e1 mov      r0, r7
00170A9C: 0610a0e1 mov      r1, r6
00170AA0: 0520a0e1 mov      r2, r5
00170AA4: 0830a0e1 mov      r3, r8
00170AA8: 10d08de2 add      sp, sp, #0x10
00170AAC: f041bde8 pop      {r4, r5, r6, r7, r8, lr}
00170AB0: 061800ea b        #0x176ad0
00170AB4: 34009de5 ldr      r0, [sp, #0x34]
00170AB8: 08108de5 str      r1, [sp, #8]
00170ABC: 0610a0e1 mov      r1, r6
00170AC0: 0520a0e1 mov      r2, r5
00170AC4: 0830a0e1 mov      r3, r8
00170AC8: 0c008de5 str      r0, [sp, #0xc]
00170ACC: 0700a0e1 mov      r0, r7
00170AD0: 010000eb bl       #0x170adc
00170AD4: 10d08de2 add      sp, sp, #0x10
00170AD8: f081bde8 pop      {r4, r5, r6, r7, r8, pc}
00170ADC: f04f2de9 push     {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00170AE0: 1cb08de2 add      fp, sp, #0x1c
00170AE4: 47df4de2 sub      sp, sp, #0x11c
00170AE8: 1fd0c3e7 bfc      sp, #0, #4
00170AEC: 0150a0e1 mov      r5, r1
00170AF0: 00a0a0e1 mov      sl, r0
00170AF4: 10809be5 ldr      r8, [fp, #0x10]
00170AF8: 0370a0e1 mov      r7, r3
00170AFC: 0290a0e1 mov      sb, r2
00170B00: 6d00d5e5 ldrb     r0, [r5, #0x6d]
00170B04: 080050e3 cmp      r0, #8
00170B08: 1100008a bhi      #0x170b54
00170B0C: 0110a0e3 mov      r1, #1
00170B10: 122100e3 movw     r2, #0x112
00170B14: 110012e1 tst      r2, r1, lsl r0
00170B18: 0d00000a beq      #0x170b54
00170B1C: 1000d5e5 ldrb     r0, [r5, #0x10]
00170B20: 000050e3 cmp      r0, #0
00170B24: 0700000a beq      #0x170b48
00170B28: 6e10d5e5 ldrb     r1, [r5, #0x6e]
00170B2C: 0960a0e1 mov      r6, sb
00170B30: 000051e3 cmp      r1, #0
00170B34: 0d00000a beq      #0x170b70
00170B38: 030050e3 cmp      r0, #3
00170B3C: 0f00001a bne      #0x170b80
00170B40: 0c0095e5 ldr      r0, [r5, #0xc]
00170B44: 120000ea b        #0x170b94
00170B48: 0c0095e5 ldr      r0, [r5, #0xc]
00170B4C: 0960a0e1 mov      r6, sb
00170B50: 070000ea b        #0x170b74
00170B54: 0200a0e3 mov      r0, #2
00170B58: 7860a0e3 mov      r6, #0x78
00170B5C: 0600c5e5 strb     r0, [r5, #6]
00170B60: 280401e3 movw     r0, #0x1428
00170B64: 000089e0 add      r0, sb, r0
00170B68: 28008de5 str      r0, [sp, #0x28]
00170B6C: a50100ea b        #0x171208
00170B70: 700095e5 ldr      r0, [r5, #0x70]
00170B74: 0010a0e3 mov      r1, #0
00170B78: 24108de5 str      r1, [sp, #0x24]
00170B7C: 060000ea b        #0x170b9c
00170B80: 030051e3 cmp      r1, #3
00170B84: 0100001a bne      #0x170b90
00170B88: 700095e5 ldr      r0, [r5, #0x70]
00170B8C: 000000ea b        #0x170b94
00170B90: 0000a0e3 mov      r0, #0
00170B94: 24008de5 str      r0, [sp, #0x24]
00170B98: 0000a0e3 mov      r0, #0
00170B9C: 2c008de5 str      r0, [sp, #0x2c]
00170BA0: 0490a0e3 mov      sb, #4
00170BA4: 400095e5 ldr      r0, [r5, #0x40]
00170BA8: 010310e3 tst      r0, #0x4000000
00170BAC: 0400001a bne      #0x170bc4
00170BB0: 0390a0e3 mov      sb, #3
00170BB4: 010410e3 tst      r0, #0x1000000
00170BB8: 0590a003 moveq    sb, #5
00170BBC: 02031003 tsteq    r0, #0x8000000
00170BC0: 7100000a beq      #0x170d8c
00170BC4: 74079fe5 ldr      r0, [pc, #0x774]
00170BC8: 00009fe7 ldr      r0, [pc, r0]
00170BCC: 000090e5 ldr      r0, [r0]
00170BD0: bb1904eb bl       #0x2772c4
00170BD4: 281401e3 movw     r1, #0x1428
00170BD8: 0620a0e1 mov      r2, r6
00170BDC: 0080a0e1 mov      r8, r0
00170BE0: 7c0203e3 movw     r0, #0x327c
00170BE4: 2c309de5 ldr      r3, [sp, #0x2c]
00170BE8: 0110b2e7 ldr      r1, [r2, r1]!
00170BEC: b00098e1 ldrh     r0, [r8, r0]
00170BF0: 28208de5 str      r2, [sp, #0x28]
00170BF4: b62100e3 movw     r2, #0x1b6
00170BF8: b21091e1 ldrh     r1, [r1, r2]
00170BFC: 010050e1 cmp      r0, r1