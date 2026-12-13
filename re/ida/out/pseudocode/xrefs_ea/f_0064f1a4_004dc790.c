void __usercall sub_4DC790(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  double v3; // st7
  int v4; // eax
  int v5; // eax
  long double v6; // st7
  double v7; // st6
  double v8; // st7
  int v9; // ecx
  int v10; // ebx
  int v11; // eax
  int v12; // edx
  int v13; // ecx
  int v14; // edx
  float *v15; // edi
  float *v16; // eax
  float *v17; // eax
  float *v18; // edx
  float *v19; // eax
  float *v20; // eax
  float *v21; // edx
  int *v22; // edx
  int v23; // eax
  int v24; // eax
  float *v25; // edi
  float *v26; // eax
  float *v27; // eax
  float *v28; // edx
  float *v29; // eax
  float *v30; // eax
  float *v31; // edx
  float *v32; // edx
  int v33; // eax
  double v34; // st7
  double v35; // st6
  double v36; // st7
  double v37; // st7
  double v38; // st7
  int v39; // ecx
  float v40; // [esp+4h] [ebp-FAh]
  float v41; // [esp+8h] [ebp-F6h]
  char v42[36]; // [esp+10h] [ebp-EEh] BYREF
  float v43; // [esp+34h] [ebp-CAh] BYREF
  float v44; // [esp+38h] [ebp-C6h]
  float v45; // [esp+3Ch] [ebp-C2h]
  float v46; // [esp+40h] [ebp-BEh]
  float v47; // [esp+44h] [ebp-BAh] BYREF
  float v48; // [esp+48h] [ebp-B6h]
  float v49; // [esp+4Ch] [ebp-B2h]
  float v50; // [esp+50h] [ebp-AEh]
  float v51; // [esp+54h] [ebp-AAh] BYREF
  float v52; // [esp+58h] [ebp-A6h]
  float v53; // [esp+5Ch] [ebp-A2h]
  float v54; // [esp+60h] [ebp-9Eh]
  float v55; // [esp+64h] [ebp-9Ah] BYREF
  float v56; // [esp+68h] [ebp-96h]
  float v57; // [esp+6Ch] [ebp-92h]
  float v58; // [esp+70h] [ebp-8Eh]
  _DWORD v59[3]; // [esp+74h] [ebp-8Ah] BYREF
  int v60; // [esp+80h] [ebp-7Eh] BYREF
  float v61; // [esp+84h] [ebp-7Ah]
  float v62; // [esp+88h] [ebp-76h]
  float v63; // [esp+8Ch] [ebp-72h]
  int v64; // [esp+90h] [ebp-6Eh] BYREF
  float v65; // [esp+94h] [ebp-6Ah]
  float v66[2]; // [esp+98h] [ebp-66h] BYREF
  float v67[2]; // [esp+A0h] [ebp-5Eh] BYREF
  int v68; // [esp+A8h] [ebp-56h] BYREF
  float v69; // [esp+ACh] [ebp-52h]
  float v70[2]; // [esp+B0h] [ebp-4Eh] BYREF
  float v71[4]; // [esp+B8h] [ebp-46h] BYREF
  int v72; // [esp+C8h] [ebp-36h]
  float v73; // [esp+CCh] [ebp-32h] BYREF
  int v74; // [esp+D0h] [ebp-2Eh]
  int v75; // [esp+D4h] [ebp-2Ah]
  BOOL v76; // [esp+D8h] [ebp-26h]
  int v77; // [esp+DCh] [ebp-22h]
  float v78; // [esp+E0h] [ebp-1Eh]
  float v79; // [esp+E4h] [ebp-1Ah]
  float v80; // [esp+E8h] [ebp-16h]
  float v81; // [esp+ECh] [ebp-12h]
  float v82; // [esp+F0h] [ebp-Eh]
  char *v83; // [esp+F4h] [ebp-Ah]
  int v84; // [esp+F8h] [ebp-6h]
  float v85; // [esp+FCh] [ebp-2h]
  float v86; // [esp+100h] [ebp+2h]
  float v87; // [esp+104h] [ebp+6h] BYREF
  int v88; // [esp+108h] [ebp+Ah]
  int v89; // [esp+10Ch] [ebp+Eh]
  int v90; // [esp+110h] [ebp+12h]
  char *v91; // [esp+114h] [ebp+16h]
  int j; // [esp+118h] [ebp+1Ah]
  int v93; // [esp+11Ch] [ebp+1Eh]
  float v94; // [esp+120h] [ebp+22h]
  int v95; // [esp+124h] [ebp+26h]
  int v96; // [esp+128h] [ebp+2Ah]
  int v97; // [esp+12Ch] [ebp+2Eh]
  int v98; // [esp+130h] [ebp+32h]
  int m; // [esp+134h] [ebp+36h]
  int v100; // [esp+138h] [ebp+3Ah] BYREF
  int v101; // [esp+13Ch] [ebp+3Eh]
  int v102; // [esp+140h] [ebp+42h] BYREF
  int k; // [esp+144h] [ebp+46h]
  float v104; // [esp+148h] [ebp+4Ah]
  int v105; // [esp+14Ch] [ebp+4Eh]
  float *v106; // [esp+150h] [ebp+52h]
  int v107; // [esp+154h] [ebp+56h]
  int v108; // [esp+158h] [ebp+5Ah]
  int v109; // [esp+15Ch] [ebp+5Eh]
  float v110; // [esp+160h] [ebp+62h]
  float v111; // [esp+164h] [ebp+66h]
  float v112; // [esp+168h] [ebp+6Ah]
  float v113; // [esp+16Ch] [ebp+6Eh]
  int i; // [esp+170h] [ebp+72h]
  float v115; // [esp+174h] [ebp+76h]
  float v116; // [esp+178h] [ebp+7Ah]
  int v117; // [esp+17Ch] [ebp+7Eh]
  float v118; // [esp+180h] [ebp+82h]
  float v119; // [esp+184h] [ebp+86h]
  int *v120; // [esp+188h] [ebp+8Ah]
  int v121; // [esp+18Ch] [ebp+8Eh]
  float v122; // [esp+190h] [ebp+92h]
  float v123; // [esp+194h] [ebp+96h]
  int *v124; // [esp+198h] [ebp+9Ah]
  float v125; // [esp+19Ch] [ebp+9Eh]
  float v126; // [esp+1A0h] [ebp+A2h]
  int *v127; // [esp+1A4h] [ebp+A6h]
  int *v128; // [esp+1A8h] [ebp+AAh]
  int v129; // [esp+1ACh] [ebp+AEh]
  int v130; // [esp+1B0h] [ebp+B2h]
  float *v131; // [esp+1B4h] [ebp+B6h]
  float *v132; // [esp+1B8h] [ebp+BAh]
  float v133; // [esp+1BCh] [ebp+BEh]
  char *v134; // [esp+1C0h] [ebp+C2h]
  float v135; // [esp+1C4h] [ebp+C6h]
  float v136; // [esp+1C8h] [ebp+CAh]
  char *v137; // [esp+1CCh] [ebp+CEh]
  float v138; // [esp+1D0h] [ebp+D2h]
  float v139; // [esp+1D4h] [ebp+D6h]
  char *v140; // [esp+1D8h] [ebp+DAh]
  int v141; // [esp+1DCh] [ebp+DEh]

  v72 = a1;
  v77 = a2;
  v85 = *(float *)&dword_811550[4 * a1];
  v79 = dword_811558[4 * a1];
  v86 = *(float *)&dword_81154C[4 * a1];
  v78 = *(float *)&dword_811554[4 * a1];
  if ( dword_7C4BEC == 1 )
    v2 = v72;
  else
    v2 = dword_7C4D24;
  v93 = v2;
  v91 = sub_4CEE80(v72);
  v76 = (*(_BYTE *)(v77 + 504) & 0x20) != 0;
  v90 = *((_DWORD *)v91 + 18);
  dword_81A600[v72] = 0;
  if ( v90 > 1065353216 )
  {
    v3 = flt_599C77;
    flt_81A578[v72] = (v85 + v79) * flt_599C77;
    flt_81A580[v72] = v3 * (v86 + v78);
  }
  if ( *((_DWORD *)v91 + 19) == 0 || *((_DWORD *)v91 + 19) == 2 )
  {
    v97 = *(_DWORD *)(v77 + 248);
    v98 = dword_65A9D0;
    i = 0;
    v115 = 0.0;
    v116 = 0.0;
    while ( i < 12 )
    {
      v115 = v115 + *(float *)(dword_64F1A4 + 84 * v97 + 24);
      v116 = v116 + *(float *)(dword_64F1A4 + 84 * v97 + 32);
      if ( v97 + 1 >= v98 )
        v4 = 0;
      else
        v4 = v97 + 1;
      v97 = v4;
      ++i;
    }
    v97 = *(_DWORD *)(v77 + 248);
    for ( i = 0; i < 12; ++i )
    {
      v115 = v115 + *(float *)(dword_64F1A4 + 84 * v97 + 24);
      v116 = v116 + *(float *)(dword_64F1A4 + 84 * v97 + 32);
      if ( v97 - 1 < 0 )
        v5 = v98;
      else
        v5 = v97;
      v97 = v5 - 1;
    }
    sub_547250(v115, v116);
    *(float *)&v96 = v115;
    if ( *(int *)(v77 + 2568) >= 148 )
    {
      *(float *)&v96 = *(float *)&v96 + flt_599C77;
      if ( v96 >= 1065353216 )
        *(float *)&v96 = *(float *)&v96 + flt_599C7B;
    }
    if ( dword_7C4CF0 != 0 )
    {
      *(float *)&v96 = *(float *)&v96 + flt_599C77;
      if ( v96 >= 1065353216 )
        *(float *)&v96 = *(float *)&v96 + flt_599C7B;
    }
    v6 = *(float *)&v96 * flt_599C7F;
    flt_81A574 = cos(v6);
    flt_81A570 = sin(v6);
  }
  sub_4DBA60(v72, *(float *)(v77 + 8), *(float *)(v77 + 16), (float *)&v68);
  if ( v90 > 1065353216 )
  {
    *(float *)&v68 = *(float *)&v68 - flt_81A578[v72];
    v69 = v69 - flt_81A580[v72];
    flt_81A578[v72] = flt_81A578[v72] - *(float *)&v68;
    flt_81A580[v72] = flt_81A580[v72] - v69;
    *(float *)&v68 = *(float *)&v68 + flt_81A578[v72];
    v69 = v69 + flt_81A580[v72];
  }
  if ( dword_829060 != 0 )
  {
    v7 = flt_81A5E8 * flt_599C77;
    v8 = flt_599C77 * flt_81A5EC;
    flt_81A608[80 * v72 + 5 * dword_81A600[v72]] = *(float *)&v68 - v7;
    flt_81A60C[80 * v72 + 5 * dword_81A600[v72]] = v69 - v8;
    flt_81A610[80 * v72 + 5 * dword_81A600[v72]] = v7 + *(float *)&v68;
    flt_81A614[80 * v72 + 5 * dword_81A600[v72]] = v8 + v69;
    dword_81A618[80 * v72 + 5 * dword_81A600[v72]++] = *(_DWORD *)(v77 + 488);
  }
  if ( sub_4DE8F0() == 0 || dword_853A98 >= 640 )
  {
    v137 = sub_4CEE80(v72);
    if ( *((_DWORD *)v137 + 19) != 0 && *((_DWORD *)v137 + 19) != 2 )
    {
      v135 = *(float *)dword_810D3C;
      v136 = dword_810D40[0];
    }
    else
    {
      v135 = *(float *)dword_810D3C * flt_81A574 - dword_810D40[0] * flt_81A570;
      v136 = dword_810D40[0] * flt_81A574 + *(float *)dword_810D3C * flt_81A570;
      if ( (LODWORD(v135) | 0x80000000) == 0xFFC00000 )
        v135 = 0.0;
      if ( (LODWORD(v136) | 0x80000000) == 0xFFC00000 )
        v136 = 0.0;
    }
    if ( dword_7C4CF4 != 0 )
      v123 = -1.0;
    else
      v123 = 1.0;
    v62 = v123 * flt_81A588[v72] * v135 + flt_81A578[v72];
    v63 = flt_81A580[v72] - flt_81A588[v72] * v136;
    for ( j = 1; ; ++j )
    {
      if ( j >= dword_81153C )
        goto LABEL_126;
      v140 = sub_4CEE80(v72);
      if ( *((_DWORD *)v140 + 19) != 0 && *((_DWORD *)v140 + 19) != 2 )
      {
        v138 = *(float *)&dword_810D3C[2 * j];
        v139 = dword_810D40[2 * j];
      }
      else
      {
        v138 = *(float *)&dword_810D3C[2 * j] * flt_81A574 - dword_810D40[2 * j] * flt_81A570;
        v139 = dword_810D40[2 * j] * flt_81A574 + *(float *)&dword_810D3C[2 * j] * flt_81A570;
        if ( (LODWORD(v138) | 0x80000000) == 0xFFC00000 )
          v138 = 0.0;
        if ( (LODWORD(v139) | 0x80000000) == 0xFFC00000 )
          v139 = 0.0;
      }
      v125 = dword_7C4CF4 != 0 ? -1.0 : 1.0;
      *(float *)&v64 = v125 * flt_81A588[v72] * v138 + flt_81A578[v72];
      v65 = flt_81A580[v72] - flt_81A588[v72] * v139;
      v43 = v62;
      v44 = v63;
      v45 = *(float *)&v64;
      v46 = v65;
      v14 = dword_81A5D0[v72];
      v117 = -1;
      v127 = &dword_81156C;
      if ( v14 != 0 )
        break;
      v47 = v43;
      v48 = v44;
      v49 = v45;
      v50 = v46;
LABEL_117:
      v22 = &v127[8 * *v127 + 1];
      *v127 += 2;
      *(float *)v22 = v47;
      *((float *)v22 + 1) = v48;
      *((float *)v22 + 8) = v49;
      *((float *)v22 + 9) = v50;
      v23 = v117;
      v22[4] = v117;
      v22[12] = v23;
LABEL_118:
      v62 = *(float *)&v64;
      v63 = v65;
    }
    v15 = (float *)dword_7CBAC4[v72];
    v132 = &v47;
    v124 = &v100;
    v129 = 0;
    v100 = 0;
    if ( (v43 >= (double)v15[1] || v45 >= (double)v15[1])
      && (v43 <= (double)v15[3] || v45 <= (double)v15[3])
      && (v44 >= (double)*v15 || v46 >= (double)*v15)
      && (v44 <= (double)v15[2] || v46 <= (double)v15[2]) )
    {
      if ( v43 < (double)v15[1] || v43 > (double)v15[3] || v44 < (double)*v15 || v44 > (double)v15[2] )
      {
        v70[0] = v43;
        v70[1] = v44;
        v17 = sub_4D0EF0(v70, &v43, 1, v15, v124);
        if ( v17 != nullptr )
        {
          v18 = v132;
          *v132 = *v17;
          v18[1] = v17[1];
        }
        else
        {
          v129 = 1;
        }
      }
      else
      {
        v16 = v132;
        *v132 = v43;
        v16[1] = v44;
      }
      if ( v129 != 0 )
      {
LABEL_116:
        if ( v129 != 0 )
          goto LABEL_118;
        goto LABEL_117;
      }
      if ( v45 >= (double)v15[1] && v45 <= (double)v15[3] && v46 >= (double)*v15 && v46 <= (double)v15[2] )
      {
        v19 = v132;
        v132[2] = v45;
        v19[3] = v46;
        goto LABEL_116;
      }
      v71[0] = v45;
      v71[1] = v46;
      v20 = sub_4D0EF0(v71, &v43, 1, v15, v124);
      if ( v20 != nullptr )
      {
        v21 = v132;
        v132[2] = *v20;
        v21[3] = v20[1];
        goto LABEL_116;
      }
    }
    v129 = 1;
    goto LABEL_116;
  }
  v101 = 0;
  v95 = 0;
  v83 = sub_4CEE80(v72);
  if ( *((_DWORD *)v83 + 19) != 0 && *((_DWORD *)v83 + 19) != 2 )
  {
    v81 = *(float *)dword_810D3C;
    v82 = dword_810D40[0];
  }
  else
  {
    v81 = *(float *)dword_810D3C * flt_81A574 - dword_810D40[0] * flt_81A570;
    v82 = dword_810D40[0] * flt_81A574 + *(float *)dword_810D3C * flt_81A570;
    if ( (LODWORD(v81) | 0x80000000) == 0xFFC00000 )
      v81 = 0.0;
    if ( (LODWORD(v82) | 0x80000000) == 0xFFC00000 )
      v82 = 0.0;
  }
  if ( dword_7C4CF4 != 0 )
    v118 = -1.0;
  else
    v118 = 1.0;
  *(float *)&v64 = v118 * flt_81A588[v72] * v81 + flt_81A578[v72];
  v65 = flt_81A580[v72] - flt_81A588[v72] * v82;
  if ( *(float *)&v64 >= (double)*(float *)&dword_811550[4 * v72] )
  {
    if ( *(float *)&v64 >= (double)dword_811558[4 * v72] )
    {
      v10 = v101;
      LOBYTE(v10) = v101 | 2;
      v101 = v10;
    }
  }
  else
  {
    v9 = v101;
    LOBYTE(v9) = v101 | 1;
    v101 = v9;
  }
  if ( v65 >= (double)*(float *)&dword_81154C[4 * v72] )
  {
    if ( v65 >= (double)*(float *)&dword_811554[4 * v72] )
      v101 |= 4u;
  }
  else
  {
    v101 |= 8u;
  }
  for ( j = 1; j < dword_81153C; ++j )
  {
    v95 = v101;
    v101 = 0;
    v62 = *(float *)&v64;
    v63 = v65;
    v134 = sub_4CEE80(v72);
    if ( *((_DWORD *)v134 + 19) != 0 && *((_DWORD *)v134 + 19) != 2 )
    {
      v133 = *(float *)&dword_810D3C[2 * j];
      v94 = dword_810D40[2 * j];
    }
    else
    {
      v133 = *(float *)&dword_810D3C[2 * j] * flt_81A574 - dword_810D40[2 * j] * flt_81A570;
      v94 = dword_810D40[2 * j] * flt_81A574 + *(float *)&dword_810D3C[2 * j] * flt_81A570;
      if ( (LODWORD(v133) | 0x80000000) == 0xFFC00000 )
        v133 = 0.0;
      if ( (LODWORD(v94) | 0x80000000) == 0xFFC00000 )
        v94 = 0.0;
    }
    if ( dword_7C4CF4 != 0 )
      v119 = -1.0;
    else
      v119 = 1.0;
    *(float *)&v64 = v119 * flt_81A588[v72] * v133 + flt_81A578[v72];
    v65 = flt_81A580[v72] - flt_81A588[v72] * v94;
    if ( *(float *)&v64 >= (double)*(float *)&dword_811550[4 * v72] )
    {
      if ( *(float *)&v64 >= (double)dword_811558[4 * v72] )
      {
        v11 = v101;
        LOBYTE(v11) = v101 | 2;
        v101 = v11;
      }
    }
    else
    {
      v101 |= 1u;
    }
    if ( v65 >= (double)*(float *)&dword_81154C[4 * v72] )
    {
      if ( v65 >= (double)*(float *)&dword_811554[4 * v72] )
      {
        v13 = v101;
        LOBYTE(v13) = v101 | 4;
        v101 = v13;
      }
    }
    else
    {
      v12 = v101;
      LOBYTE(v12) = v101 | 8;
      v101 = v12;
    }
    if ( (v95 | v101) == 0 )
    {
      v106 = (float *)((char *)&unk_811570 + 32 * dword_81156C);
      dword_81156C += 2;
      *v106 = v62;
      v106[1] = v63;
      v106[4] = NAN;
      v106 += 8;
      *v106 = *(float *)&v64;
      v106[1] = v65;
      v106[4] = NAN;
    }
  }
LABEL_126:
  sub_4DBA60(v72, *(float *)dword_64F1A4, *(float *)(dword_64F1A4 + 8), (float *)&v64);
  if ( *((_DWORD *)v91 + 19) != 0 && *((_DWORD *)v91 + 19) != 2 )
  {
    v104 = *(float *)(dword_64F1A4 + 36);
    v80 = *(float *)(dword_64F1A4 + 44);
  }
  else
  {
    v104 = *(float *)(dword_64F1A4 + 36) * flt_81A574 - *(float *)(dword_64F1A4 + 44) * flt_81A570;
    v80 = *(float *)(dword_64F1A4 + 36) * flt_81A570 + *(float *)(dword_64F1A4 + 44) * flt_81A574;
  }
  if ( dword_7C4CF4 != 0 )
    v126 = -1.0;
  else
    v126 = 1.0;
  v51 = v126 * flt_599C83 * v104 + *(float *)&v64;
  v52 = v65 - flt_599C83 * v80;
  if ( dword_7C4CF4 != 0 )
    v122 = -1.0;
  else
    v122 = 1.0;
  v53 = *(float *)&v64 - v122 * flt_599C83 * v104;
  v54 = flt_599C83 * v80 + v65;
  v24 = dword_81A5D0[v72];
  v121 = -1;
  v128 = &dword_81156C;
  if ( v24 != 0 )
  {
    v25 = (float *)dword_7CBAC4[v72];
    v131 = &v55;
    v120 = &v102;
    v130 = 0;
    v102 = 0;
    if ( (v51 >= (double)v25[1] || v53 >= (double)v25[1])
      && (v51 <= (double)v25[3] || v53 <= (double)v25[3])
      && (v52 >= (double)*v25 || v54 >= (double)*v25)
      && (v52 <= (double)v25[2] || v54 <= (double)v25[2]) )
    {
      if ( v51 < (double)v25[1] || v51 > (double)v25[3] || v52 < (double)*v25 || v52 > (double)v25[2] )
      {
        v66[0] = v51;
        v66[1] = v52;
        v27 = sub_4D0EF0(v66, &v51, 1, v25, v120);
        if ( v27 != nullptr )
        {
          v28 = v131;
          *v131 = *v27;
          v28[1] = v27[1];
        }
        else
        {
          v130 = 1;
        }
      }
      else
      {
        v26 = v131;
        *v131 = v51;
        v26[1] = v52;
      }
      if ( v130 != 0 )
      {
LABEL_163:
        if ( v130 != 0 )
          goto LABEL_165;
        goto LABEL_164;
      }
      if ( v53 >= (double)v25[1] && v53 <= (double)v25[3] && v54 >= (double)*v25 && v54 <= (double)v25[2] )
      {
        v29 = v131;
        v131[2] = v53;
        v29[3] = v54;
        goto LABEL_163;
      }
      v67[0] = v53;
      v67[1] = v54;
      v30 = sub_4D0EF0(v67, &v51, 1, v25, v120);
      if ( v30 != nullptr )
      {
        v31 = v131;
        v131[2] = *v30;
        v31[3] = v30[1];
        goto LABEL_163;
      }
    }
    v130 = 1;
    goto LABEL_163;
  }
  v55 = v51;
  v56 = v52;
  v57 = v53;
  v58 = v54;
LABEL_164:
  v32 = (float *)&v128[8 * *v128 + 1];
  *v128 += 2;
  *v32 = v55;
  v32[1] = v56;
  v32[8] = v57;
  v32[9] = v58;
  v33 = v121;
  *((_DWORD *)v32 + 4) = v121;
  *((_DWORD *)v32 + 12) = v33;
LABEL_165:
  sub_4DBC20(v72, v77, v76);
  sub_4DE520();
  sub_4EC690();
  for ( k = 0; k < dword_661A7C; ++k )
  {
    v74 = dword_661C48[k];
    if ( v74 != 0 && v74 != v77 )
    {
      v105 = sub_4DC610(v77, v74);
      if ( v105 > 0 )
      {
        sub_4DBC20(v72, v74, v76);
        v89 = sub_4DC000(v72, v74, &v87, (float *)&v60, &v73);
      }
      if ( v105 > 1 && dword_829060 != 0 && v89 == 0 )
      {
        v34 = dbl_599C8B;
        flt_81A608[80 * v72 + 5 * dword_81A600[v72]] = *(float *)&v60 - v87 * dbl_599C8B;
        flt_81A60C[80 * v72 + 5 * dword_81A600[v72]] = v61 - v73 * v34;
        flt_81A610[80 * v72 + 5 * dword_81A600[v72]] = v87 * v34 + *(float *)&v60;
        flt_81A614[80 * v72 + 5 * dword_81A600[v72]] = v34 * v73 + v61;
        dword_81A618[80 * v72 + 5 * dword_81A600[v72]++] = *(_DWORD *)(v74 + 488);
      }
    }
  }
  for ( k = 0; k < dword_661A64; ++k )
  {
    v74 = dword_661AC8[k];
    if ( v74 != v77 )
    {
      v107 = sub_4DC610(v77, v74);
      if ( v107 > 0 )
      {
        sub_4DBA60(v72, *(float *)(v74 + 8), *(float *)(v74 + 16), (float *)&v60);
        v89 = sub_4DBB70(v72, dword_81A590[*(_DWORD *)(v74 + 488)], *(float *)&v60, v61, flt_81A5F8, flt_81A5FC);
      }
      if ( v107 > 1 && dword_829060 != 0 && v89 == 0 )
      {
        v35 = flt_81A5F8 * flt_599C77;
        v36 = flt_599C77 * flt_81A5FC;
        flt_81A608[80 * v72 + 5 * dword_81A600[v72]] = *(float *)&v60 - v35;
        flt_81A60C[80 * v72 + 5 * dword_81A600[v72]] = v61 - v36;
        flt_81A610[80 * v72 + 5 * dword_81A600[v72]] = v35 + *(float *)&v60;
        flt_81A614[80 * v72 + 5 * dword_81A600[v72]] = v36 + v61;
        dword_81A618[80 * v72 + 5 * dword_81A600[v72]++] = *(_DWORD *)(v74 + 488);
      }
    }
  }
  if ( dword_7C3C00 == 1 )
  {
    v108 = dword_81A590[0] & 0xFFFFFF | 0x7F000000;
    sub_4C69F0((int)v59, (int)v42);
    v41 = (double)v59[2] * flt_599C93;
    v141 = v59[0];
    v40 = flt_599C93 * (double)v59[0];
    sub_4DBA60(v72, v40, v41, (float *)&v60);
    sub_4DBB70(v72, v108, *(float *)&v60, v61, flt_81A5F0, flt_81A5F4);
  }
  if ( v76 )
    sub_4DC000(v72, v77, &v87, (float *)&v68, &v73);
  else
    sub_4DBB70(v72, dword_81A590[*(_DWORD *)(v77 + 488)], *(float *)&v68, v69, flt_81A5E8, flt_81A5EC);
  if ( dword_829060 != 0 && dword_828FDC == 0 )
  {
    v109 = -1;
    dword_8ADBF4 = 0;
    v88 = dword_853B84;
    v84 = dword_853B88;
    for ( m = 0; m < dword_81A600[v72]; ++m )
    {
      v141 = v88;
      if ( (double)v88 >= flt_81A608[80 * v72 + 5 * m] )
      {
        v141 = v84;
        if ( (double)v84 >= flt_81A60C[80 * v72 + 5 * m] )
        {
          v141 = v88;
          if ( (double)v88 <= flt_81A610[80 * v72 + 5 * m] )
          {
            v141 = v84;
            if ( (double)v84 <= flt_81A614[80 * v72 + 5 * m] )
            {
              v109 = m;
              break;
            }
          }
        }
      }
    }
    if ( v109 != -1 )
    {
      if ( (byte_821B39 & 1) != 0 )
      {
        v37 = (double)dword_853A98;
        v110 = v37 * dbl_599C9B;
        v111 = v37 * dbl_599CA3;
        v38 = (double)dword_853A9C;
        v112 = v38 * dbl_599CAB;
        v113 = v38 * dbl_599CB3;
        if ( dword_7C4BE4 < 2
          || (v141 = v88, (double)v88 < v110)
          || (v141 = v88, (double)v88 > v111)
          || (v141 = v84, (double)v84 < v112)
          || (v141 = v84, (double)v84 > v113) )
        {
          if ( dword_7C4BE4 != 2 || dword_8290AC == 0 )
          {
            unk_821B38 = 0;
            dword_7C4D28[v72] = dword_81A618[80 * v72 + 5 * v109];
            sub_43A990(v72, dword_7C4D28[v72]);
          }
        }
      }
      if ( dword_81A618[80 * v72 + 5 * v109] >= 0 )
      {
        sub_52F950(1058642330);
        sub_52FA80();
        v75 = (int)_CHP(v39);
        if ( v75 + v88 >= dword_853A98 )
          v88 = dword_853A98 - 8 - v75;
        sub_52F670();
      }
    }
  }
}
