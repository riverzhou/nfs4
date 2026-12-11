int __userpurge sub_436A20@<eax>(int a1@<eax>, int *a2@<edx>, int a3@<ecx>, int *a4@<ebx>, int *a5, int a6)
{
  BOOL v6; // eax
  int v7; // ecx
  double v8; // st7
  double v9; // st6
  double v10; // st7
  double v11; // st7
  double v12; // st6
  double v13; // st7
  double v14; // st7
  double v15; // st6
  double v16; // st6
  double v17; // st7
  int v18; // edx
  double v19; // st6
  double v20; // st7
  int v21; // edx
  double v22; // st7
  double v23; // st6
  double v24; // st7
  double v25; // st7
  int v26; // edx
  double v27; // st7
  double v28; // st6
  double v29; // st7
  int v30; // edx
  double v31; // st7
  double v32; // st6
  double v33; // st7
  int v34; // edx
  int v35; // esi
  int v36; // edi
  int v37; // eax
  int v38; // edx
  int v39; // esi
  int *v40; // edx
  float v42; // [esp+4h] [ebp-1DEh]
  float v43[15]; // [esp+E0h] [ebp-102h] BYREF
  float v44; // [esp+11Ch] [ebp-C6h]
  float v45; // [esp+120h] [ebp-C2h]
  float v46; // [esp+124h] [ebp-BEh]
  float v47; // [esp+128h] [ebp-BAh]
  float v48; // [esp+12Ch] [ebp-B6h]
  float v49; // [esp+130h] [ebp-B2h]
  float v50; // [esp+134h] [ebp-AEh]
  float v51; // [esp+138h] [ebp-AAh]
  float v52; // [esp+13Ch] [ebp-A6h]
  float v53; // [esp+140h] [ebp-A2h]
  float v54; // [esp+144h] [ebp-9Eh]
  float v55; // [esp+148h] [ebp-9Ah]
  float v56; // [esp+14Ch] [ebp-96h]
  float v57; // [esp+150h] [ebp-92h]
  float v58; // [esp+154h] [ebp-8Eh]
  float v59; // [esp+158h] [ebp-8Ah]
  float v60; // [esp+15Ch] [ebp-86h]
  float v61; // [esp+160h] [ebp-82h]
  float v62; // [esp+164h] [ebp-7Eh]
  float v63; // [esp+168h] [ebp-7Ah]
  float v64; // [esp+16Ch] [ebp-76h]
  float v65; // [esp+170h] [ebp-72h]
  float v66; // [esp+174h] [ebp-6Eh]
  float v67; // [esp+178h] [ebp-6Ah]
  float v68; // [esp+17Ch] [ebp-66h]
  float v69; // [esp+180h] [ebp-62h]
  float v70; // [esp+184h] [ebp-5Eh]
  float v71; // [esp+188h] [ebp-5Ah]
  float v72; // [esp+18Ch] [ebp-56h]
  float v73; // [esp+190h] [ebp-52h]
  float v74; // [esp+194h] [ebp-4Eh]
  float v75; // [esp+198h] [ebp-4Ah]
  float v76; // [esp+19Ch] [ebp-46h]
  float v77; // [esp+1A0h] [ebp-42h]
  float v78; // [esp+1A4h] [ebp-3Eh]
  float v79; // [esp+1A8h] [ebp-3Ah]
  float v80; // [esp+1ACh] [ebp-36h]
  float v81; // [esp+1B0h] [ebp-32h]
  float v82; // [esp+1B4h] [ebp-2Eh]
  float v83; // [esp+1B8h] [ebp-2Ah]
  float v84; // [esp+1BCh] [ebp-26h]
  float v85; // [esp+1C0h] [ebp-22h]
  int *v86; // [esp+1C4h] [ebp-1Eh]
  int v87; // [esp+1C8h] [ebp-1Ah]
  int *v88; // [esp+1CCh] [ebp-16h]
  int v89; // [esp+1D0h] [ebp-12h]
  BOOL v90; // [esp+1D4h] [ebp-Eh]
  int v91; // [esp+1D8h] [ebp-Ah]
  int v92; // [esp+1DCh] [ebp-6h]
  int v93; // [esp+1E4h] [ebp+2h]
  int v94; // [esp+1E8h] [ebp+6h]
  int v95; // [esp+1ECh] [ebp+Ah]
  int v96; // [esp+1F0h] [ebp+Eh]
  int *v97; // [esp+1F4h] [ebp+12h]
  int v98; // [esp+1F8h] [ebp+16h]
  char *v99; // [esp+1FCh] [ebp+1Ah]
  int v100; // [esp+200h] [ebp+1Eh]
  int v101; // [esp+204h] [ebp+22h]
  int v102; // [esp+208h] [ebp+26h]
  int v103; // [esp+20Ch] [ebp+2Ah]
  int v104; // [esp+210h] [ebp+2Eh]
  int v105; // [esp+214h] [ebp+32h]
  int v106; // [esp+218h] [ebp+36h]
  int v107; // [esp+21Ch] [ebp+3Ah]
  float v108; // [esp+220h] [ebp+3Eh]
  float v109; // [esp+224h] [ebp+42h]
  float v110; // [esp+228h] [ebp+46h]
  int v111; // [esp+22Ch] [ebp+4Ah]
  int v112; // [esp+230h] [ebp+4Eh]
  int v113; // [esp+234h] [ebp+52h]
  int v114; // [esp+238h] [ebp+56h]
  int v115; // [esp+23Ch] [ebp+5Ah]
  int v116; // [esp+240h] [ebp+5Eh]
  int v117; // [esp+244h] [ebp+62h]
  int v118; // [esp+248h] [ebp+66h]
  int v119; // [esp+24Ch] [ebp+6Ah]
  int v120; // [esp+250h] [ebp+6Eh]
  int *v121; // [esp+254h] [ebp+72h]
  int v122; // [esp+25Ch] [ebp+7Ah]

  v91 = a1;
  v86 = a2;
  v88 = a4;
  v92 = a3;
  v6 = dword_7C4CF8 != 0 && *(_DWORD *)v91 != 1;
  v90 = v6;
  v97 = &dword_5E05B4[378 * v92];
  v105 = 0;
  v93 = *v86;
  v95 = *a5;
  v87 = a5[1];
  while ( --v95 != -1 )
  {
    if ( *(_DWORD *)v87 == 4 )
    {
      v7 = 32 * *(_DWORD *)(v87 + 32);
      v106 = dword_828FD8;
      dword_828FD8 += v7 + 31;
      LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
      if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
        sub_4010E0(aRenderGettmRam);
      v98 = dword_5E0B60[378 * v92];
      v99 = &byte_64F3C8[3 * *(unsigned __int16 *)(v98 + 20 * *(_DWORD *)(v87 + 4) + 14)];
      if ( *v99 == -1 )
      {
        v113 = *(_DWORD *)(v87 + 40);
        v8 = *(float *)(v87 + 12);
        v114 = v106;
        v71 = v8 - *(float *)(v91 + 8);
        v72 = *(float *)(v87 + 16) - *(float *)(v91 + 12);
        v73 = *(float *)(v87 + 20) - *(float *)(v91 + 16);
        v9 = v71 * *(float *)(v91 + 72) + v72 * *(float *)(v91 + 84) + v73 * *(float *)(v91 + 96);
        v10 = v71 * *(float *)(v91 + 76) + v72 * *(float *)(v91 + 88) + v73 * *(float *)(v91 + 100);
        v43[12] = v71 * *(float *)(v91 + 68) + v72 * *(float *)(v91 + 80) + v73 * *(float *)(v91 + 92);
        v43[13] = v9;
        v43[14] = v10;
        sub_53A0A0(v113, v106);
        if ( v90 )
          goto LABEL_52;
        goto LABEL_53;
      }
      if ( *v99 == -2 )
      {
        v99[2] = *(_BYTE *)(v87 + 8);
        sub_4381A0();
        v116 = *(_DWORD *)(v87 + 40);
        v11 = *(float *)(v87 + 12);
        v89 = v106;
        v44 = v11 - *(float *)(v91 + 8);
        v45 = *(float *)(v87 + 16) - *(float *)(v91 + 12);
        v46 = *(float *)(v87 + 20) - *(float *)(v91 + 16);
        v12 = v44 * *(float *)(v91 + 72) + v45 * *(float *)(v91 + 84) + v46 * *(float *)(v91 + 96);
        v13 = v44 * *(float *)(v91 + 76) + v45 * *(float *)(v91 + 88) + v46 * *(float *)(v91 + 100);
        v83 = v44 * *(float *)(v91 + 68) + v45 * *(float *)(v91 + 80) + v46 * *(float *)(v91 + 92);
        v84 = v12;
        v85 = v13;
        sub_54B9E0(v91 + 68, v91 + 68);
        sub_53A0A0(v116, v89);
        if ( v90 )
          goto LABEL_52;
        goto LABEL_53;
      }
      if ( sub_41F220() == 1 )
      {
        v99[2] = *(_BYTE *)(v87 + 8);
        v14 = v62 + *(float *)(v87 + 12);
        v15 = v63 + *(float *)(v87 + 16);
        v64 = v64 + *(float *)(v87 + 20);
        v63 = v15;
        v62 = v14;
        sub_41F010();
        sub_4380E0(v43, v99[2] << 8);
        v122 = *(_DWORD *)(v87 + 40);
        v107 = v106;
        v77 = v62 - *(float *)(v91 + 8);
        v78 = v63 - *(float *)(v91 + 12);
        v79 = v64 - *(float *)(v91 + 16);
        v16 = v77 * *(float *)(v91 + 72) + v78 * *(float *)(v91 + 84) + v79 * *(float *)(v91 + 96);
        v17 = v77 * *(float *)(v91 + 76) + v78 * *(float *)(v91 + 88) + v79 * *(float *)(v91 + 100);
        v47 = v77 * *(float *)(v91 + 68) + v78 * *(float *)(v91 + 80) + v79 * *(float *)(v91 + 92);
        v48 = v16;
        v49 = v17;
        sub_54B9E0(v91 + 68, v91 + 68);
        sub_53A0A0(v122, v107);
        if ( v90 )
          goto LABEL_52;
        goto LABEL_53;
      }
      sub_41EB40();
      *v99 = -2;
    }
    else
    {
      if ( *(_DWORD *)v87 == 3 )
      {
        sub_41EC50(v43);
        v18 = 32 * *(_DWORD *)(v87 + 32);
        v106 = dword_828FD8;
        dword_828FD8 += v18 + 31;
        LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
        if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
          sub_4010E0(aRenderGettmRam);
        v100 = *(_DWORD *)(v87 + 40);
        v101 = v106;
        v65 = v62 - *(float *)(v91 + 8);
        v66 = v63 - *(float *)(v91 + 12);
        v67 = v64 - *(float *)(v91 + 16);
        v19 = v65 * *(float *)(v91 + 72) + v66 * *(float *)(v91 + 84) + v67 * *(float *)(v91 + 96);
        v20 = v65 * *(float *)(v91 + 76) + v66 * *(float *)(v91 + 88) + v67 * *(float *)(v91 + 100);
        v74 = v65 * *(float *)(v91 + 68) + v66 * *(float *)(v91 + 80) + v67 * *(float *)(v91 + 92);
        v75 = v19;
        v76 = v20;
        sub_54B9E0(v91 + 68, v91 + 68);
        sub_53A0A0(v100, v101);
        if ( !v90 )
          goto LABEL_53;
        goto LABEL_52;
      }
      if ( *(_DWORD *)v87 != 5 )
      {
        if ( *(_DWORD *)v87 == 2 )
        {
          v109 = *(float *)(v87 + 12) - *(float *)(v91 + 8);
          v110 = *(float *)(v87 + 20) - *(float *)(v91 + 16);
          v25 = v109;
          sub_547250(v109, v110);
          v108 = v25;
          v42 = v108;
          sub_546CB0(SLOBYTE(v42));
          v26 = 32 * *(_DWORD *)(v87 + 32);
          v106 = dword_828FD8;
          dword_828FD8 += v26 + 31;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            sub_4010E0(aRenderGettmRam);
          v111 = *(_DWORD *)(v87 + 40);
          v27 = *(float *)(v87 + 12) - *(float *)(v91 + 8);
          v112 = v106;
          v68 = v27;
          v69 = *(float *)(v87 + 16) - *(float *)(v91 + 12);
          v70 = *(float *)(v87 + 20) - *(float *)(v91 + 16);
          v28 = v68 * *(float *)(v91 + 72) + v69 * *(float *)(v91 + 84) + v70 * *(float *)(v91 + 96);
          v29 = v68 * *(float *)(v91 + 76) + v69 * *(float *)(v91 + 88) + v70 * *(float *)(v91 + 100);
          v43[9] = v68 * *(float *)(v91 + 68) + v69 * *(float *)(v91 + 80) + v70 * *(float *)(v91 + 92);
          v43[10] = v28;
          v43[11] = v29;
          sub_54B9E0(v91 + 68, v91 + 68);
          sub_53A0A0(v111, v112);
          if ( !v90 )
            goto LABEL_53;
        }
        else if ( *(_DWORD *)v87 == 6 )
        {
          v115 = *(_DWORD *)(v87 + 28);
          if ( sub_438DE0(a3, *(_DWORD *)(v115 + 252)) == 0 )
            goto LABEL_63;
          v30 = 32 * *(_DWORD *)(v87 + 32);
          v106 = dword_828FD8;
          dword_828FD8 += v30 + 31;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            sub_4010E0(aRenderGettmRam);
          v120 = v115 + 52;
          v117 = *(_DWORD *)(v87 + 40);
          v31 = *(float *)(v115 + 8);
          v118 = v106;
          v53 = v31 - *(float *)(v91 + 8);
          v54 = *(float *)(v115 + 12) - *(float *)(v91 + 12);
          v55 = *(float *)(v115 + 16) - *(float *)(v91 + 16);
          v32 = v53 * *(float *)(v91 + 72) + v54 * *(float *)(v91 + 84) + v55 * *(float *)(v91 + 96);
          v33 = v53 * *(float *)(v91 + 76) + v54 * *(float *)(v91 + 88) + v55 * *(float *)(v91 + 100);
          v80 = v53 * *(float *)(v91 + 68) + v54 * *(float *)(v91 + 80) + v55 * *(float *)(v91 + 92);
          v81 = v32;
          v82 = v33;
          sub_54B9E0(v91 + 68, v91 + 68);
          sub_53A0A0(v117, v118);
          if ( !v90 )
            goto LABEL_53;
        }
        else
        {
          v34 = 32 * *(_DWORD *)(v87 + 32);
          v106 = dword_828FD8;
          dword_828FD8 += v34 + 31;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            sub_4010E0(aRenderGettmRam);
          v35 = *(_DWORD *)(v87 + 32);
          v121 = *(int **)(v87 + 40);
          v36 = v106;
          sub_454100(v106);
          while ( --v35 != -1 )
          {
            v36 += 32;
            a3 = (int)(v121 + 1);
            v37 = *v121++;
            *(_DWORD *)(v36 - 16) = v37;
          }
          if ( !v90 )
            goto LABEL_53;
        }
LABEL_52:
        sub_435BD0(*(_DWORD *)(v87 + 36), v106, v91);
        goto LABEL_53;
      }
      v102 = *(_DWORD *)(v87 + 28);
      if ( a6 == 1 )
      {
        v56 = *(float *)v102 - *(float *)(v91 + 8);
        v57 = *(float *)(v102 + 4) - *(float *)(v91 + 12);
        v58 = *(float *)(v102 + 8) - *(float *)(v91 + 16);
        if ( v57 * v57 + v56 * v56 + v58 * v58 > flt_5928BD )
          goto LABEL_63;
      }
      else if ( sub_438DE0(a3, *(int *)(v102 + 52) >> 3) == 0 || a6 == 0 )
      {
        goto LABEL_63;
      }
      v21 = 32 * *(_DWORD *)(v87 + 32);
      v106 = dword_828FD8;
      dword_828FD8 += v21 + 31;
      LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
      if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
        sub_4010E0(aRenderGettmRam);
      v119 = v102 + 12;
      v103 = *(_DWORD *)(v87 + 40);
      v22 = *(float *)v102;
      v104 = v106;
      v59 = v22 - *(float *)(v91 + 8);
      v60 = *(float *)(v102 + 4) - *(float *)(v91 + 12);
      v61 = *(float *)(v102 + 8) - *(float *)(v91 + 16);
      v23 = v59 * *(float *)(v91 + 72) + v60 * *(float *)(v91 + 84) + v61 * *(float *)(v91 + 96);
      v24 = v59 * *(float *)(v91 + 76) + v60 * *(float *)(v91 + 88) + v61 * *(float *)(v91 + 100);
      v50 = v59 * *(float *)(v91 + 68) + v60 * *(float *)(v91 + 80) + v61 * *(float *)(v91 + 92);
      v51 = v23;
      v52 = v24;
      sub_54B9E0(v91 + 68, v91 + 68);
      sub_53A0A0(v103, v104);
      if ( v90 )
        goto LABEL_52;
LABEL_53:
      v38 = *(_DWORD *)(v87 + 44) << 6;
      v94 = dword_828FD8;
      if ( v38 + dword_828FD8 - dword_828FD0 <= dword_828FD4 )
      {
        v96 = sub_434C20(v106, *(_DWORD *)(v87 + 48));
        if ( v96 != 0 )
        {
          v94 = dword_828FD8;
          v39 = dword_828FD8 + (v96 << 6);
          dword_828FD8 = v39 + 31;
          LOBYTE(dword_828FD8) = (v39 + 31) & 0xE0;
          a3 = dword_828FD4;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            sub_4010E0(aRenderGettmRam);
          if ( v93 != 0 )
            v40 = (int *)v93;
          else
            v40 = v88;
          *v40 = v94;
          v93 = dword_828FD8 - 64;
        }
        v105 += *(_DWORD *)(v87 + 44);
LABEL_63:
        v87 += 52;
      }
      else
      {
        v87 += 52;
      }
    }
  }
  *v86 = v93;
  return v105;
}
