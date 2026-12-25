00168000: 004ab6ee vmov.f32 s8, #5.000000e-01
00168004: 117a8ded vstr     s14, [sp, #0x44]
00168008: 043a23ee vmul.f32 s6, s6, s8
0016800C: 041a21ee vmul.f32 s2, s2, s8
00168010: 120acded vstr     s1, [sp, #0x48]
00168014: 4c608de5 str      r6, [sp, #0x4c]
00168018: 422a33ee vsub.f32 s4, s6, s4
0016801C: 407a31ee vsub.f32 s14, s2, s0
00168020: 141a8ded vstr     s2, [sp, #0x50]
00168024: 153a8ded vstr     s6, [sp, #0x54]
00168028: 020a22ee vmul.f32 s0, s4, s4
0016802C: 042a26ee vmul.f32 s4, s12, s8
00168030: 070a07ee vmla.f32 s0, s14, s14
00168034: 162a8ded vstr     s4, [sp, #0x58]
00168038: 451a32ee vsub.f32 s2, s4, s10
0016803C: 5c608de5 str      r6, [sp, #0x5c]
00168040: 010a01ee vmla.f32 s0, s2, s2
00168044: c01ab1ee vsqrt.f32 s2, s0
00168048: c11ab4ee vcmpe.f32 s2, s2
0016804C: 10faf1ee vmrs     apsr_nzcv, fpscr
00168050: 0100007a bvc      #0x16805c
00168054: 601f4aeb bl       #0x13efddc
00168058: 401ab0ee vmov.f32 s2, s0
0016805C: 080a97ed vldr     s0, [r7, #0x20]
00168060: 7c008de2 add      r0, sp, #0x7c
00168064: 80208de2 add      r2, sp, #0x80
00168068: 90308de2 add      r3, sp, #0x90
0016806C: 0910a0e1 mov      r1, sb
00168070: 00008de5 str      r0, [sp]
00168074: 10008de2 add      r0, sp, #0x10
00168078: 000a31ee vadd.f32 s0, s2, s0
0016807C: 180a8ded vstr     s0, [sp, #0x60]
00168080: 05feffeb bl       #0x16789c
00168084: 010050e3 cmp      r0, #1
00168088: 0f00001a bne      #0x1680cc
0016808C: 240a9ded vldr     s0, [sp, #0x90]
00168090: 251a9ded vldr     s2, [sp, #0x94]
00168094: 262a9ded vldr     s4, [sp, #0x98]
00168098: 003a99ed vldr     s6, [sb]
0016809C: 036a99ed vldr     s12, [sb, #0xc]
001680A0: 014a99ed vldr     s8, [sb, #4]
001680A4: 025a99ed vldr     s10, [sb, #8]
001680A8: 0000a0e3 mov      r0, #0
001680AC: 0160a0e3 mov      r6, #1
001680B0: 0c0088e5 str      r0, [r8, #0xc]
001680B4: 403a06ee vmls.f32 s6, s12, s0
001680B8: 414a06ee vmls.f32 s8, s12, s2
001680BC: 425a06ee vmls.f32 s10, s12, s4
001680C0: 003a88ed vstr     s6, [r8]
001680C4: 014a88ed vstr     s8, [r8, #4]
001680C8: 025a88ed vstr     s10, [r8, #8]
001680CC: 0600a0e1 mov      r0, r6
001680D0: 18d04be2 sub      sp, fp, #0x18
001680D4: f08bbde8 pop      {r4, r5, r6, r7, r8, sb, fp, pc}
001680D8: 704c2de9 push     {r4, r5, r6, sl, fp, lr}
001680DC: 10b08de2 add      fp, sp, #0x10
001680E0: 68d04de2 sub      sp, sp, #0x68
001680E4: 1fd0c3e7 bfc      sp, #0, #4
001680E8: 0250a0e1 mov      r5, r2
001680EC: ff2f0fe3 movw     r2, #0xffff
001680F0: 0060a0e3 mov      r6, #0
001680F4: 0340a0e1 mov      r4, r3
001680F8: 0d30a0e1 mov      r3, sp
001680FC: 7f2f47e3 movt     r2, #0x7f7f
00168100: 3c608de5 str      r6, [sp, #0x3c]
00168104: 4c608de5 str      r6, [sp, #0x4c]
00168108: 0c608de5 str      r6, [sp, #0xc]
0016810C: 1c608de5 str      r6, [sp, #0x1c]
00168110: 50208de5 str      r2, [sp, #0x50]
00168114: 20208de5 str      r2, [sp, #0x20]
00168118: 30208de2 add      r2, sp, #0x30
0016811C: 54608de5 str      r6, [sp, #0x54]
00168120: 24608de5 str      r6, [sp, #0x24]
00168124: 5860cde5 strb     r6, [sp, #0x58]
00168128: 2860cde5 strb     r6, [sp, #0x28]
0016812C: 41a419eb bl       #0x7d1238
00168130: 010050e3 cmp      r0, #1
00168134: 1500001a bne      #0x168190
00168138: 100a9ded vldr     s0, [sp, #0x40]
0016813C: 143a9ded vldr     s6, [sp, #0x50]
00168140: 111a9ded vldr     s2, [sp, #0x44]
00168144: 122a9ded vldr     s4, [sp, #0x48]
00168148: 0c6085e5 str      r6, [r5, #0xc]
0016814C: 000a23ee vmul.f32 s0, s6, s0
00168150: 011a23ee vmul.f32 s2, s6, s2
00168154: 022a23ee vmul.f32 s4, s6, s4
00168158: 000a85ed vstr     s0, [r5]
0016815C: 011a85ed vstr     s2, [r5, #4]
00168160: 022a85ed vstr     s4, [r5, #8]
00168164: 040a9ded vldr     s0, [sp, #0x10]
00168168: 083a9ded vldr     s6, [sp, #0x20]
0016816C: 051a9ded vldr     s2, [sp, #0x14]
00168170: 062a9ded vldr     s4, [sp, #0x18]
00168174: 0c6084e5 str      r6, [r4, #0xc]
00168178: 000a23ee vmul.f32 s0, s6, s0
0016817C: 011a23ee vmul.f32 s2, s6, s2
00168180: 022a23ee vmul.f32 s4, s6, s4
00168184: 000a84ed vstr     s0, [r4]
00168188: 011a84ed vstr     s2, [r4, #4]
0016818C: 022a84ed vstr     s4, [r4, #8]
00168190: 10d04be2 sub      sp, fp, #0x10
00168194: 708cbde8 pop      {r4, r5, r6, sl, fp, pc}
00168198: 30482de9 push     {r4, r5, fp, lr}
0016819C: 08b08de2 add      fp, sp, #8
001681A0: 30d04de2 sub      sp, sp, #0x30
001681A4: 1fd0c3e7 bfc      sp, #0, #4
001681A8: 0030a0e1 mov      r3, r0
001681AC: ff0f0fe3 movw     r0, #0xffff
001681B0: 0050a0e3 mov      r5, #0
001681B4: 0240a0e1 mov      r4, r2
001681B8: 0d20a0e1 mov      r2, sp
001681BC: 7f0f47e3 movt     r0, #0x7f7f
001681C0: 0c508de5 str      r5, [sp, #0xc]
001681C4: 1c508de5 str      r5, [sp, #0x1c]
001681C8: 20008de5 str      r0, [sp, #0x20]
001681CC: 0100a0e1 mov      r0, r1
001681D0: 0310a0e1 mov      r1, r3
001681D4: 0030a0e3 mov      r3, #0
001681D8: 24508de5 str      r5, [sp, #0x24]
001681DC: 2850cde5 strb     r5, [sp, #0x28]
001681E0: 14a419eb bl       #0x7d1238
001681E4: 010050e3 cmp      r0, #1
001681E8: 0600001a bne      #0x168208
001681EC: 00109de5 ldr      r1, [sp]
001681F0: 001084e5 str      r1, [r4]
001681F4: 04109de5 ldr      r1, [sp, #4]
001681F8: 041084e5 str      r1, [r4, #4]
001681FC: 08109de5 ldr      r1, [sp, #8]
00168200: 081084e5 str      r1, [r4, #8]
00168204: 0c5084e5 str      r5, [r4, #0xc]
00168208: 08d04be2 sub      sp, fp, #8
0016820C: 3088bde8 pop      {r4, r5, fp, pc}
00168210: 002ab6ee vmov.f32 s4, #5.000000e-01
00168214: 011a91ed vldr     s2, [r1, #4]
00168218: 823a20ee vmul.f32 s6, s1, s4
0016821C: 012a90ed vldr     s4, [r0, #4]
00168220: 434a31ee vsub.f32 s8, s2, s6
00168224: c42ab4ee vcmpe.f32 s4, s8
00168228: 10faf1ee vmrs     apsr_nzcv, fpscr
0016822C: 110000ba blt      #0x168278
00168230: 011a33ee vadd.f32 s2, s6, s2
00168234: c12ab4ee vcmpe.f32 s4, s2
00168238: 10faf1ee vmrs     apsr_nzcv, fpscr
0016823C: 0d00005a bpl      #0x168278
00168240: 001a91ed vldr     s2, [r1]
00168244: 003a90ed vldr     s6, [r0]
00168248: 024a90ed vldr     s8, [r0, #8]
0016824C: 022a91ed vldr     s4, [r1, #8]
00168250: 000a20ee vmul.f32 s0, s0, s0
00168254: 0100a0e3 mov      r0, #1
00168258: 422a34ee vsub.f32 s4, s8, s4
0016825C: 411a33ee vsub.f32 s2, s6, s2
00168260: 022a22ee vmul.f32 s4, s4, s4
00168264: 012a01ee vmla.f32 s4, s2, s2
00168268: c02ab4ee vcmpe.f32 s4, s0
0016826C: 10faf1ee vmrs     apsr_nzcv, fpscr
00168270: 0000a083 movhi    r0, #0
00168274: 1eff2fe1 bx       lr
00168278: 0000a0e3 mov      r0, #0
0016827C: 1eff2fe1 bx       lr
00168280: 30482de9 push     {r4, r5, fp, lr}
00168284: 08b08de2 add      fp, sp, #8
00168288: 30d04de2 sub      sp, sp, #0x30
0016828C: 1fd0c3e7 bfc      sp, #0, #4
00168290: 0030a0e1 mov      r3, r0
00168294: ff0f0fe3 movw     r0, #0xffff
00168298: 0050a0e3 mov      r5, #0
0016829C: 0240a0e1 mov      r4, r2
001682A0: 0d20a0e1 mov      r2, sp
001682A4: 7f0f47e3 movt     r0, #0x7f7f
001682A8: 0c508de5 str      r5, [sp, #0xc]
001682AC: 1c508de5 str      r5, [sp, #0x1c]
001682B0: 20008de5 str      r0, [sp, #0x20]
001682B4: 0100a0e1 mov      r0, r1
001682B8: 0310a0e1 mov      r1, r3
001682BC: 0030a0e3 mov      r3, #0
001682C0: 24508de5 str      r5, [sp, #0x24]
001682C4: 2850cde5 strb     r5, [sp, #0x28]
001682C8: 40e119eb bl       #0x7e07d0
001682CC: 010050e3 cmp      r0, #1
001682D0: 0600001a bne      #0x1682f0
001682D4: 00109de5 ldr      r1, [sp]
001682D8: 001084e5 str      r1, [r4]
001682DC: 04109de5 ldr      r1, [sp, #4]
001682E0: 041084e5 str      r1, [r4, #4]
001682E4: 08109de5 ldr      r1, [sp, #8]
001682E8: 081084e5 str      r1, [r4, #8]
001682EC: 0c5084e5 str      r5, [r4, #0xc]
001682F0: 08d04be2 sub      sp, fp, #8
001682F4: 3088bde8 pop      {r4, r5, fp, pc}
001682F8: 30482de9 push     {r4, r5, fp, lr}
001682FC: 08b08de2 add      fp, sp, #8
00168300: 30d04de2 sub      sp, sp, #0x30
00168304: 1fd0c3e7 bfc      sp, #0, #4
00168308: 0030a0e1 mov      r3, r0
0016830C: ff0f0fe3 movw     r0, #0xffff
00168310: 0050a0e3 mov      r5, #0
00168314: 0240a0e1 mov      r4, r2
00168318: 0d20a0e1 mov      r2, sp
0016831C: 7f0f47e3 movt     r0, #0x7f7f
00168320: 0c508de5 str      r5, [sp, #0xc]
00168324: 1c508de5 str      r5, [sp, #0x1c]
00168328: 20008de5 str      r0, [sp, #0x20]
0016832C: 0100a0e1 mov      r0, r1
00168330: 0310a0e1 mov      r1, r3
00168334: 0030a0e3 mov      r3, #0
00168338: 24508de5 str      r5, [sp, #0x24]
0016833C: 2850cde5 strb     r5, [sp, #0x28]
00168340: 6ee119eb bl       #0x7e0900
00168344: 010050e3 cmp      r0, #1
00168348: 0600001a bne      #0x168368
0016834C: 00109de5 ldr      r1, [sp]
00168350: 001084e5 str      r1, [r4]
00168354: 04109de5 ldr      r1, [sp, #4]
00168358: 041084e5 str      r1, [r4, #4]
0016835C: 08109de5 ldr      r1, [sp, #8]
00168360: 081084e5 str      r1, [r4, #8]
00168364: 0c5084e5 str      r5, [r4, #0xc]
00168368: 08d04be2 sub      sp, fp, #8
0016836C: 3088bde8 pop      {r4, r5, fp, pc}
00168370: 30482de9 push     {r4, r5, fp, lr}
00168374: 08b08de2 add      fp, sp, #8
00168378: 30d04de2 sub      sp, sp, #0x30
0016837C: 1fd0c3e7 bfc      sp, #0, #4
00168380: 0240a0e1 mov      r4, r2
00168384: ff2f0fe3 movw     r2, #0xffff
00168388: 0050a0e3 mov      r5, #0
0016838C: 0d30a0e1 mov      r3, sp
00168390: 7f2f47e3 movt     r2, #0x7f7f
00168394: 0c508de5 str      r5, [sp, #0xc]
00168398: 1c508de5 str      r5, [sp, #0x1c]
0016839C: 20208de5 str      r2, [sp, #0x20]
001683A0: 0020a0e3 mov      r2, #0
001683A4: 24508de5 str      r5, [sp, #0x24]
001683A8: 2850cde5 strb     r5, [sp, #0x28]
001683AC: 07e119eb bl       #0x7e07d0
001683B0: 010050e3 cmp      r0, #1
001683B4: 0600001a bne      #0x1683d4
001683B8: 00109de5 ldr      r1, [sp]
001683BC: 001084e5 str      r1, [r4]
001683C0: 04109de5 ldr      r1, [sp, #4]
001683C4: 041084e5 str      r1, [r4, #4]
001683C8: 08109de5 ldr      r1, [sp, #8]
001683CC: 081084e5 str      r1, [r4, #8]
001683D0: 0c5084e5 str      r5, [r4, #0xc]
001683D4: 08d04be2 sub      sp, fp, #8
001683D8: 3088bde8 pop      {r4, r5, fp, pc}
001683DC: 30482de9 push     {r4, r5, fp, lr}
001683E0: 08b08de2 add      fp, sp, #8
001683E4: 30d04de2 sub      sp, sp, #0x30
001683E8: 1fd0c3e7 bfc      sp, #0, #4
001683EC: 0240a0e1 mov      r4, r2
001683F0: ff2f0fe3 movw     r2, #0xffff
001683F4: 0050a0e3 mov      r5, #0
001683F8: 0d30a0e1 mov      r3, sp
001683FC: 7f2f47e3 movt     r2, #0x7f7f
00168400: 0c508de5 str      r5, [sp, #0xc]
00168404: 1c508de5 str      r5, [sp, #0x1c]
00168408: 20208de5 str      r2, [sp, #0x20]
0016840C: 0020a0e3 mov      r2, #0
00168410: 24508de5 str      r5, [sp, #0x24]
00168414: 2850cde5 strb     r5, [sp, #0x28]
00168418: 38e119eb bl       #0x7e0900
0016841C: 010050e3 cmp      r0, #1
00168420: 0600001a bne      #0x168440
00168424: 00109de5 ldr      r1, [sp]
00168428: 001084e5 str      r1, [r4]
0016842C: 04109de5 ldr      r1, [sp, #4]
00168430: 041084e5 str      r1, [r4, #4]
00168434: 08109de5 ldr      r1, [sp, #8]
00168438: 081084e5 str      r1, [r4, #8]
0016843C: 0c5084e5 str      r5, [r4, #0xc]
00168440: 08d04be2 sub      sp, fp, #8
00168444: 3088bde8 pop      {r4, r5, fp, pc}
00168448: 30482de9 push     {r4, r5, fp, lr}
0016844C: 08b08de2 add      fp, sp, #8
00168450: 30d04de2 sub      sp, sp, #0x30
00168454: 1fd0c3e7 bfc      sp, #0, #4
00168458: 0030a0e1 mov      r3, r0
0016845C: ff0f0fe3 movw     r0, #0xffff
00168460: 0050a0e3 mov      r5, #0
00168464: 0240a0e1 mov      r4, r2
00168468: 0d20a0e1 mov      r2, sp
0016846C: 7f0f47e3 movt     r0, #0x7f7f
00168470: 0c508de5 str      r5, [sp, #0xc]
00168474: 1c508de5 str      r5, [sp, #0x1c]
00168478: 20008de5 str      r0, [sp, #0x20]
0016847C: 0100a0e1 mov      r0, r1
00168480: 0310a0e1 mov      r1, r3
00168484: 0030a0e3 mov      r3, #0
00168488: 24508de5 str      r5, [sp, #0x24]
0016848C: 2850cde5 strb     r5, [sp, #0x28]
00168490: 69e119eb bl       #0x7e0a3c
00168494: 010050e3 cmp      r0, #1
00168498: 0600001a bne      #0x1684b8
0016849C: 00109de5 ldr      r1, [sp]
001684A0: 001084e5 str      r1, [r4]
001684A4: 04109de5 ldr      r1, [sp, #4]
001684A8: 041084e5 str      r1, [r4, #4]
001684AC: 08109de5 ldr      r1, [sp, #8]
001684B0: 081084e5 str      r1, [r4, #8]
001684B4: 0c5084e5 str      r5, [r4, #0xc]
001684B8: 08d04be2 sub      sp, fp, #8
001684BC: 3088bde8 pop      {r4, r5, fp, pc}
001684C0: 704c2de9 push     {r4, r5, r6, sl, fp, lr}
001684C4: 10b08de2 add      fp, sp, #0x10
001684C8: 68d04de2 sub      sp, sp, #0x68
001684CC: 1fd0c3e7 bfc      sp, #0, #4
001684D0: 0250a0e1 mov      r5, r2
001684D4: ff2f0fe3 movw     r2, #0xffff
001684D8: 0060a0e3 mov      r6, #0
001684DC: 0340a0e1 mov      r4, r3
001684E0: 0d30a0e1 mov      r3, sp
001684E4: 7f2f47e3 movt     r2, #0x7f7f
001684E8: 3c608de5 str      r6, [sp, #0x3c]
001684EC: 4c608de5 str      r6, [sp, #0x4c]
001684F0: 0c608de5 str      r6, [sp, #0xc]
001684F4: 1c608de5 str      r6, [sp, #0x1c]
001684F8: 50208de5 str      r2, [sp, #0x50]
001684FC: 20208de5 str      r2, [sp, #0x20]
00168500: 30208de2 add      r2, sp, #0x30
00168504: 54608de5 str      r6, [sp, #0x54]
00168508: 24608de5 str      r6, [sp, #0x24]
0016850C: 5860cde5 strb     r6, [sp, #0x58]
00168510: 2860cde5 strb     r6, [sp, #0x28]
00168514: ade019eb bl       #0x7e07d0
00168518: 010050e3 cmp      r0, #1
0016851C: 1500001a bne      #0x168578
00168520: 100a9ded vldr     s0, [sp, #0x40]
00168524: 143a9ded vldr     s6, [sp, #0x50]
00168528: 111a9ded vldr     s2, [sp, #0x44]
0016852C: 122a9ded vldr     s4, [sp, #0x48]
00168530: 0c6085e5 str      r6, [r5, #0xc]
00168534: 000a23ee vmul.f32 s0, s6, s0
00168538: 011a23ee vmul.f32 s2, s6, s2
0016853C: 022a23ee vmul.f32 s4, s6, s4
00168540: 000a85ed vstr     s0, [r5]
00168544: 011a85ed vstr     s2, [r5, #4]
00168548: 022a85ed vstr     s4, [r5, #8]
0016854C: 040a9ded vldr     s0, [sp, #0x10]
00168550: 083a9ded vldr     s6, [sp, #0x20]
00168554: 051a9ded vldr     s2, [sp, #0x14]
00168558: 062a9ded vldr     s4, [sp, #0x18]
0016855C: 0c6084e5 str      r6, [r4, #0xc]
00168560: 000a23ee vmul.f32 s0, s6, s0
00168564: 011a23ee vmul.f32 s2, s6, s2
00168568: 022a23ee vmul.f32 s4, s6, s4
0016856C: 000a84ed vstr     s0, [r4]
00168570: 011a84ed vstr     s2, [r4, #4]
00168574: 022a84ed vstr     s4, [r4, #8]
00168578: 10d04be2 sub      sp, fp, #0x10
0016857C: 708cbde8 pop      {r4, r5, r6, sl, fp, pc}
00168580: 10402de9 push     {r4, lr}
00168584: 88009fe5 ldr      r0, [pc, #0x88]
00168588: 00409fe7 ldr      r4, [pc, r0]
0016858C: 0400a0e1 mov      r0, r4
00168590: b90719eb bl       #0x7aa47c
00168594: 001090e5 ldr      r1, [r0]
00168598: 1c3094e5 ldr      r3, [r4, #0x1c]
0016859C: 1020a0e3 mov      r2, #0x10
001685A0: 204091e5 ldr      r4, [r1, #0x20]
001685A4: 3010a0e3 mov      r1, #0x30
001685A8: 34ff2fe1 blx      r4
001685AC: 64109fe5 ldr      r1, [pc, #0x64]
001685B0: ff20a0e3 mov      r2, #0xff
001685B4: 01109fe7 ldr      r1, [pc, r1]
001685B8: 081081e2 add      r1, r1, #8
001685BC: 001080e5 str      r1, [r0]
001685C0: 0010a0e3 mov      r1, #0
001685C4: 0410c0e5 strb     r1, [r0, #4]
001685C8: 0510c0e5 strb     r1, [r0, #5]
001685CC: 0620c0e5 strb     r2, [r0, #6]
001685D0: fe25a0e3 mov      r2, #0x3f800000
001685D4: 0710c0e5 strb     r1, [r0, #7]
001685D8: 0810c0e5 strb     r1, [r0, #8]
001685DC: 0c1080e5 str      r1, [r0, #0xc]
001685E0: 1010c0e5 strb     r1, [r0, #0x10]
001685E4: 142080e5 str      r2, [r0, #0x14]
001685E8: 2c209fe5 ldr      r2, [pc, #0x2c]
001685EC: 1c1080e5 str      r1, [r0, #0x1c]
001685F0: 181080e5 str      r1, [r0, #0x18]
001685F4: 02209fe7 ldr      r2, [pc, r2]
001685F8: 180092e8 ldm      r2, {r3, r4}
001685FC: 082092e5 ldr      r2, [r2, #8]
00168600: 282080e5 str      r2, [r0, #0x28]
00168604: 244080e5 str      r4, [r0, #0x24]
00168608: 203080e5 str      r3, [r0, #0x20]
0016860C: 2c1080e5 str      r1, [r0, #0x2c]
00168610: 1080bde8 pop      {r4, pc}