00951A80: f04f2de9 push     {r4, r5, r6, r7, r8, sb, sl, fp, lr}
00951A84: 04d04de2 sub      sp, sp, #4
00951A88: 108b2ded vpush    {d8, d9, d10, d11, d12, d13, d14, d15}
00951A8C: 70d04de2 sub      sp, sp, #0x70
00951A90: 00a0a0e1 mov      sl, r0
00951A94: a4049ae5 ldr      r0, [sl, #0x4a4]
00951A98: 000050e3 cmp      r0, #0
00951A9C: 7204000a beq      #0x952c6c
00951AA0: 90549ae5 ldr      r5, [sl, #0x490]
00951AA4: e18a9fed vldr     s16, [pc, #0x384]
00951AA8: e1ba9fed vldr     s22, [pc, #0x384]
00951AAC: 00cab7ee vmov.f32 s24, #1.000000e+00
00951AB0: b63400e3 movw     r3, #0x4b6
00951AB4: b4c400e3 movw     ip, #0x4b4
00951AB8: 0040e0e3 mvn      r4, #0
00951ABC: 0060a0e3 mov      r6, #0
00951AC0: 30a08de5 str      sl, [sp, #0x30]
00951AC4: 010005e2 and      r0, r5, #1
00951AC8: 50508de5 str      r5, [sp, #0x50]
00951ACC: 2c008de5 str      r0, [sp, #0x2c]
00951AD0: f80f9fe5 ldr      r0, [pc, #0xff8]
00951AD4: 00009fe7 ldr      r0, [pc, r0]
00951AD8: 14008de5 str      r0, [sp, #0x14]
00951ADC: f00f9fe5 ldr      r0, [pc, #0xff0]
00951AE0: 00009fe7 ldr      r0, [pc, r0]
00951AE4: 04008de5 str      r0, [sp, #4]
00951AE8: e80f9fe5 ldr      r0, [pc, #0xfe8]
00951AEC: 00009fe7 ldr      r0, [pc, r0]
00951AF0: 00008de5 str      r0, [sp]
00951AF4: e00f9fe5 ldr      r0, [pc, #0xfe0]
00951AF8: 00009fe7 ldr      r0, [pc, r0]
00951AFC: 18008de5 str      r0, [sp, #0x18]
00951B00: 6c0000ea b        #0x951cb8
00951B04: 00c08ee5 str      ip, [lr]
00951B08: 0810a0e1 mov      r1, r8
00951B0C: c405b1e5 ldr      r0, [r1, #0x5c4]!
00951B10: 100081e5 str      r0, [r1, #0x10]
00951B14: 00c081e5 str      ip, [r1]
00951B18: 64909de5 ldr      sb, [sp, #0x64]
00951B1C: 60409de5 ldr      r4, [sp, #0x60]
00951B20: b40598e5 ldr      r0, [r8, #0x5b4]
00951B24: 000050e3 cmp      r0, #0
00951B28: 1b00000a beq      #0x951b9c
00951B2C: 402090e5 ldr      r2, [r0, #0x40]
00951B30: 443090e5 ldr      r3, [r0, #0x44]
00951B34: 04e0a0e3 mov      lr, #4
00951B38: 0070a0e3 mov      r7, #0
00951B3C: 0060a0e3 mov      r6, #0
00951B40: 0000a0e3 mov      r0, #0
00951B44: 020057e1 cmp      r7, r2
00951B48: 0a0000aa bge      #0x951b78
00951B4C: 87518ee1 orr      r5, lr, r7, lsl #3
00951B50: 055093e7 ldr      r5, [r3, r5]
00951B54: 066085e0 add      r6, r5, r6
00951B58: 040056e1 cmp      r6, r4
00951B5C: 020000da ble      #0x951b6c
00951B60: 8750a0e1 lsl      r5, r7, #1
00951B64: 055193e7 ldr      r5, [r3, r5, lsl #2]
00951B68: 000085e1 orr      r0, r5, r0
00951B6C: 090056e1 cmp      r6, sb
00951B70: 017087d2 addle    r7, r7, #1
00951B74: f2ffffda ble      #0x951b44
00951B78: 000081e5 str      r0, [r1]
00951B7C: 0810a0e1 mov      r1, r8
00951B80: c805b1e5 ldr      r0, [r1, #0x5c8]!
00951B84: 100081e5 str      r0, [r1, #0x10]
00951B88: 00c081e5 str      ip, [r1]
00951B8C: 68009de5 ldr      r0, [sp, #0x68]
00951B90: 010050e3 cmp      r0, #1
00951B94: 0500000a beq      #0x951bb0
00951B98: 0c0400ea b        #0x952bd0
00951B9C: 00c081e5 str      ip, [r1]
00951BA0: 0810a0e1 mov      r1, r8
00951BA4: c805b1e5 ldr      r0, [r1, #0x5c8]!
00951BA8: 100081e5 str      r0, [r1, #0x10]
00951BAC: 00c081e5 str      ip, [r1]
00951BB0: b80598e5 ldr      r0, [r8, #0x5b8]
00951BB4: 000050e3 cmp      r0, #0
00951BB8: 1b00000a beq      #0x951c2c
00951BBC: 402090e5 ldr      r2, [r0, #0x40]
00951BC0: 443090e5 ldr      r3, [r0, #0x44]
00951BC4: 04e0a0e3 mov      lr, #4
00951BC8: 0070a0e3 mov      r7, #0
00951BCC: 0060a0e3 mov      r6, #0
00951BD0: 0000a0e3 mov      r0, #0
00951BD4: 020057e1 cmp      r7, r2
00951BD8: 0a0000aa bge      #0x951c08
00951BDC: 87518ee1 orr      r5, lr, r7, lsl #3
00951BE0: 055093e7 ldr      r5, [r3, r5]
00951BE4: 066085e0 add      r6, r5, r6
00951BE8: 040056e1 cmp      r6, r4
00951BEC: 020000da ble      #0x951bfc
00951BF0: 8750a0e1 lsl      r5, r7, #1
00951BF4: 055193e7 ldr      r5, [r3, r5, lsl #2]
00951BF8: 000085e1 orr      r0, r5, r0
00951BFC: 090056e1 cmp      r6, sb
00951C00: 017087d2 addle    r7, r7, #1
00951C04: f2ffffda ble      #0x951bd4
00951C08: 000081e5 str      r0, [r1]
00951C0C: 08e0a0e1 mov      lr, r8
00951C10: cc05bee5 ldr      r0, [lr, #0x5cc]!
00951C14: 10008ee5 str      r0, [lr, #0x10]
00951C18: 00c08ee5 str      ip, [lr]
00951C1C: 68009de5 ldr      r0, [sp, #0x68]
00951C20: 010050e3 cmp      r0, #1
00951C24: 0500000a beq      #0x951c40
00951C28: eb0300ea b        #0x952bdc
00951C2C: 00c081e5 str      ip, [r1]
00951C30: 08e0a0e1 mov      lr, r8
00951C34: cc05bee5 ldr      r0, [lr, #0x5cc]!
00951C38: 10008ee5 str      r0, [lr, #0x10]
00951C3C: 00c08ee5 str      ip, [lr]
00951C40: 6c009de5 ldr      r0, [sp, #0x6c]
00951C44: bc0590e5 ldr      r0, [r0, #0x5bc]
00951C48: 000050e3 cmp      r0, #0
00951C4C: 1600000a beq      #0x951cac
00951C50: 402090e5 ldr      r2, [r0, #0x40]
00951C54: 443090e5 ldr      r3, [r0, #0x44]
00951C58: 64409de5 ldr      r4, [sp, #0x64]
00951C5C: 60109de5 ldr      r1, [sp, #0x60]
00951C60: 04c0a0e3 mov      ip, #4
00951C64: 0070a0e3 mov      r7, #0
00951C68: 0060a0e3 mov      r6, #0
00951C6C: 0000a0e3 mov      r0, #0
00951C70: 020057e1 cmp      r7, r2
00951C74: 0a0000aa bge      #0x951ca4
00951C78: 87518ce1 orr      r5, ip, r7, lsl #3
00951C7C: 055093e7 ldr      r5, [r3, r5]
00951C80: 066085e0 add      r6, r5, r6
00951C84: 010056e1 cmp      r6, r1
00951C88: 020000da ble      #0x951c98
00951C8C: 8750a0e1 lsl      r5, r7, #1
00951C90: 055193e7 ldr      r5, [r3, r5, lsl #2]
00951C94: 000085e1 orr      r0, r5, r0
00951C98: 040056e1 cmp      r6, r4
00951C9C: 017087d2 addle    r7, r7, #1
00951CA0: f2ffffda ble      #0x951c70
00951CA4: 00008ee5 str      r0, [lr]
00951CA8: cb0300ea b        #0x952bdc
00951CAC: 0000a0e3 mov      r0, #0
00951CB0: 00008ee5 str      r0, [lr]
00951CB4: c80300ea b        #0x952bdc
00951CB8: 060186e0 add      r0, r6, r6, lsl #2
00951CBC: 079a9aed vldr     s18, [sl, #0x1c]
00951CC0: 00738ae0 add      r7, sl, r0, lsl #6
00951CC4: 0780a0e1 mov      r8, r7
00951CC8: b300b8e1 ldrh     r0, [r8, r3]!
00951CCC: 561088e2 add      r1, r8, #0x56
00951CD0: 00aa91ed vldr     s20, [r1]
00951CD4: 010c10e3 tst      r0, #0x100
00951CD8: 3e00000a beq      #0x951dd8
00951CDC: f41400e3 movw     r1, #0x4f4
00951CE0: 011087e0 add      r1, r7, r1
00951CE4: 000a91ed vldr     s0, [r1]
00951CE8: c00ab5ee vcmpe.f32 s0, #0
00951CEC: 10faf1ee vmrs     apsr_nzcv, fpscr
00951CF0: 0400001a bne      #0x951d08
00951CF4: 512e87e2 add      r2, r7, #0x510
00951CF8: 001a92ed vldr     s2, [r2]
00951CFC: c01ab5ee vcmpe.f32 s2, #0
00951D00: 10faf1ee vmrs     apsr_nzcv, fpscr
00951D04: 3300000a beq      #0x951dd8
00951D08: 491a30ee vsub.f32 s2, s0, s18
00951D0C: c01ab5ee vcmpe.f32 s2, #0
00951D10: 001a81ed vstr     s2, [r1]
00951D14: 10faf1ee vmrs     apsr_nzcv, fpscr
00951D18: 0e00009a bls      #0x951d58
00951D1C: 4f0e87e2 add      r0, r7, #0x4f0
00951D20: 480ab0ee vmov.f32 s0, s16
00951D24: 002a90ed vldr     s4, [r0]
00951D28: c02ab5ee vcmpe.f32 s4, #0
00951D2C: 10faf1ee vmrs     apsr_nzcv, fpscr
00951D30: 0500000a beq      #0x951d4c
00951D34: 020a81ee vdiv.f32 s0, s2, s4
00951D38: 1c0500e3 movw     r0, #0x51c
00951D3C: 000087e0 add      r0, r7, r0
00951D40: b3cef9eb bl       #0x7c5814
00951D44: b4c400e3 movw     ip, #0x4b4
00951D48: b63400e3 movw     r3, #0x4b6
00951D4C: 510e87e2 add      r0, r7, #0x510
00951D50: 000a80ed vstr     s0, [r0]
00951D54: 1f0000ea b        #0x951dd8
00951D58: 0020a0e3 mov      r2, #0
00951D5C: 000055e3 cmp      r5, #0
00951D60: 002081e5 str      r2, [r1]
00951D64: ff1e0fe3 movw     r1, #0xfeff
00951D68: 102587e5 str      r2, [r7, #0x510]
00951D6C: 010000e0 and      r0, r0, r1
00951D70: b000c8e1 strh     r0, [r8]
00951D74: 1700000a beq      #0x951dd8
00951D78: 2c109de5 ldr      r1, [sp, #0x2c]
00951D7C: 0000a0e3 mov      r0, #0