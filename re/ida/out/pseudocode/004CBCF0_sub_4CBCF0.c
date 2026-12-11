int __usercall sub_4CBCF0@<eax>(int result@<eax>)
{
  int v1; // eax
  int v2; // ecx
  unsigned __int8 v3; // ch
  unsigned __int8 v4; // ch
  double v5; // st7
  double v6; // st7
  double v7; // st7
  double v8; // st7
  double v9; // st7
  float *v10; // ebx
  int v11; // ecx
  float *v12; // eax
  double v13; // st6
  double v14; // st7
  float *v15; // ebx
  double v16; // st6
  double v17; // st7
  int v18; // edx
  double v19; // st7
  float *v20; // esi
  int v21; // eax
  int v22; // eax
  char v23; // bl
  int v24; // eax
  double v25; // st7
  double v26; // st7
  double v27; // st7
  double v28; // st7
  double v29; // st7
  float *v30; // ebx
  int v31; // ecx
  float *v32; // eax
  double v33; // st6
  double v34; // st7
  float *v35; // ebx
  double v36; // st6
  double v37; // st7
  int v38; // edx
  double v39; // st7
  float *v40; // esi
  int v41; // eax
  int v42; // eax
  char v43; // bl
  int v44; // eax
  char v45; // bl
  int v46; // esi
  float *v47; // eax
  double v48; // st6
  double v49; // st7
  float *v50; // eax
  double v51; // st6
  double v52; // st7
  char v53; // bl
  char v54; // bl
  int v55; // ecx
  char v56; // bl
  int v57; // ecx
  _BYTE v58[32]; // [esp+4h] [ebp-EAh] BYREF
  _BYTE v59[32]; // [esp+24h] [ebp-CAh] BYREF
  float v60[8]; // [esp+44h] [ebp-AAh] BYREF
  float v61[8]; // [esp+64h] [ebp-8Ah]
  float v62[8]; // [esp+84h] [ebp-6Ah]
  float v63[8]; // [esp+A4h] [ebp-4Ah]
  float v64; // [esp+C4h] [ebp-2Ah]
  float v65; // [esp+C8h] [ebp-26h]
  float v66; // [esp+CCh] [ebp-22h]
  float v67; // [esp+D0h] [ebp-1Eh]
  float v68; // [esp+D4h] [ebp-1Ah]
  float v69; // [esp+D8h] [ebp-16h]
  double v70; // [esp+DCh] [ebp-12h]
  double v71; // [esp+E4h] [ebp-Ah]
  int v72; // [esp+ECh] [ebp-2h]
  int v73; // [esp+F0h] [ebp+2h]
  unsigned int v74; // [esp+F4h] [ebp+6h]
  float v75; // [esp+F8h] [ebp+Ah]
  float v76; // [esp+FCh] [ebp+Eh]
  int v77; // [esp+100h] [ebp+12h]
  int i; // [esp+104h] [ebp+16h]
  int v79; // [esp+108h] [ebp+1Ah]
  int v80; // [esp+10Ch] [ebp+1Eh]
  int v81; // [esp+110h] [ebp+22h]
  int j; // [esp+114h] [ebp+26h]
  unsigned int v83; // [esp+118h] [ebp+2Ah]
  float v84; // [esp+11Ch] [ebp+2Eh]
  float v85; // [esp+120h] [ebp+32h]
  float v86; // [esp+124h] [ebp+36h]
  int v87; // [esp+128h] [ebp+3Ah]
  float v88; // [esp+12Ch] [ebp+3Eh]
  int v89; // [esp+130h] [ebp+42h]
  float v90; // [esp+134h] [ebp+46h]
  int v91; // [esp+138h] [ebp+4Ah]
  _DWORD *v92; // [esp+13Ch] [ebp+4Eh]
  _DWORD *v93; // [esp+140h] [ebp+52h]
  _DWORD *v94; // [esp+144h] [ebp+56h]
  int v95; // [esp+148h] [ebp+5Ah]
  float v96; // [esp+14Ch] [ebp+5Eh]
  float v97; // [esp+150h] [ebp+62h]
  float v98; // [esp+154h] [ebp+66h]
  _DWORD *v99; // [esp+158h] [ebp+6Ah]
  _DWORD *v100; // [esp+15Ch] [ebp+6Eh]
  _DWORD *v101; // [esp+160h] [ebp+72h]
  unsigned int v102; // [esp+164h] [ebp+76h]
  float v103; // [esp+168h] [ebp+7Ah]
  float v104; // [esp+16Ch] [ebp+7Eh]

  v72 = result;
  if ( dword_7C3D44 == 0 )
  {
    result = v72;
    if ( *(_DWORD *)v72 != 1 )
    {
      if ( dword_7C4CF8 != 0 && dword_7C8AB4 > 0 )
      {
        for ( i = dword_7C3D44; i < 3; ++i )
        {
          if ( dword_7C6010[12 * i] != 0 && (dword_7C603C[12 * i] == 0 || (dword_853B5C & 3) != 0) )
          {
            v71 = *(double *)&qword_829058;
            *(float *)&v73 = 1.0 - (double)dword_7C6010[12 * i] / (double)dword_7C6014[12 * i];
            if ( dword_7C6038[12 * i] >= 1 )
            {
              if ( dword_7C6038[12 * i] <= 12 )
                v1 = dword_7C6038[12 * i];
              else
                v1 = 12;
            }
            else
            {
              v1 = 1;
            }
            v87 = v1;
            v88 = (1.0 - *(float *)&v73) * flt_7C6028[12 * i];
            v75 = *(float *)&v73 * flt_7C6024[12 * i];
            v74 = sub_4E9740(dword_7C6034[12 * i], dword_7C6034[12 * i]);
            v83 = sub_4E9740(dword_7C6034[12 * i], dword_7C6034[12 * i]);
            v2 = (int)(v88 * flt_5995F3);
            if ( v2 >= 0x10000 )
              BYTE1(v2) = -1;
            v74 = ((BYTE1(v2) * (v74 & 0xFF00FF)) >> 8) & 0xFF00FF
                | (BYTE1(v2) * ((v74 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
            if ( v73 > 1061997773 )
            {
              v89 = (int)((1.0 - *(float *)&v73) * flt_5995F7 * flt_5995F3);
              v3 = BYTE1(v89);
              if ( v89 >= 0x10000 )
                v3 = -1;
              v83 = ((v3 * (v83 & 0xFF00FF)) >> 8) & 0xFF00FF | (v3 * ((v83 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
              v4 = BYTE1(v89);
              if ( v89 >= 0x10000 )
                v4 = -1;
              v74 = ((v4 * (v74 & 0xFF00FF)) >> 8) & 0xFF00FF | (v4 * ((v74 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
            }
            v104 = *(float *)&v87;
            v76 = 1.0 / (double)v87;
            v77 = 0;
            j = 0;
            v86 = 0.0;
            while ( j < v87 )
            {
              v81 = 0;
              v85 = 0.0;
              while ( v81 < v87 )
              {
                v84 = v75;
                v5 = v85;
                sub_5471E0(v85);
                v104 = v5 * v84;
                v6 = v86;
                sub_5471E0(v86);
                flt_7C60A0[8 * v77] = v6 * v104 + flt_7C6018[12 * i];
                v7 = v85;
                sub_5471C0(v85);
                v104 = v7 * v84;
                v8 = v86;
                sub_5471E0(v86);
                flt_7C60A4[8 * v77] = v8 * v104 + flt_7C601C[12 * i] + flt_7C602C[12 * i];
                v70 = flt_7C6020[12 * i];
                v9 = v86;
                sub_5471C0(v86);
                flt_7C60A8[8 * v77] = v9 * v84 * dbl_5995FB + v70;
                v10 = &flt_7C60A0[8 * v77];
                v11 = v72 + 56;
                v12 = v10;
                v13 = *v12 * *(float *)(v72 + 72) + v12[1] * *(float *)(v72 + 84) + v12[2] * *(float *)(v72 + 96);
                v14 = *v12 * *(float *)(v72 + 76) + v12[1] * *(float *)(v72 + 88) + v12[2] * *(float *)(v72 + 100);
                *v10 = *v10 * *(float *)(v72 + 68)
                     + v10[1] * *(float *)(v72 + 80)
                     + v10[2] * *(float *)(v72 + 92)
                     + *(float *)(v72 + 56);
                v10[1] = v13 + *(float *)(v11 + 4);
                v10[2] = v14 + *(float *)(v11 + 8);
                if ( fabs(flt_7C60A8[8 * v77]) == 0.0 )
                  flt_7C60A8[8 * v77] = 0.000015259022;
                v96 = 1.0 / flt_7C60A8[8 * v77];
                v15 = &flt_7C60A0[8 * v77];
                v16 = flt_5B0950 * v96;
                v17 = flt_5B0954 * v96 * v15[1];
                v15[3] = v96;
                v18 = *((_DWORD *)v15 + 2);
                v19 = v17 + flt_680F9C;
                *v15 = v16 * *v15 + flt_680F98;
                *((_DWORD *)v15 + 2) = v18;
                v15[1] = v19;
                v20 = &flt_7C60A0[8 * v77];
                v21 = *((_DWORD *)v20 + 3);
                if ( v21 < 0 || v21 >= dword_680F94 )
                {
                  v23 = 16;
                }
                else
                {
                  v22 = *((_DWORD *)v20 + 1);
                  v23 = 0;
                  if ( v22 < 0 || v22 < dword_680F80 )
                  {
                    v23 = 8;
                  }
                  else if ( v22 > dword_680F84 )
                  {
                    v23 = 4;
                  }
                  v24 = *(_DWORD *)v20;
                  if ( *(int *)v20 < 0 || v24 < dword_680F78 )
                  {
                    v23 |= 1u;
                  }
                  else if ( v24 > dword_680F7C )
                  {
                    v23 |= 2u;
                  }
                }
                LOBYTE(flt_7C60A0[8 * v77 + 5]) = v23;
                dword_7C60B0[8 * v77] = v74;
                v84 = v75 * v88;
                v25 = v85;
                sub_5471E0(v85);
                v104 = v25 * v84;
                v26 = v86;
                sub_5471E0(v86);
                flt_7C72A0[8 * v77] = v26 * v104 + flt_7C6018[12 * i];
                v27 = v85;
                sub_5471C0(v85);
                v104 = v27 * v84;
                v28 = v86;
                sub_5471E0(v86);
                flt_7C72A4[8 * v77] = v28 * v104 + flt_7C601C[12 * i];
                v70 = flt_7C6020[12 * i];
                v29 = v86;
                sub_5471C0(v86);
                flt_7C72A8[8 * v77] = v29 * v84 * dbl_5995FB + v70;
                v30 = &flt_7C72A0[8 * v77];
                v31 = v72 + 56;
                v32 = v30;
                v33 = *v32 * *(float *)(v72 + 72) + v32[1] * *(float *)(v72 + 84) + v32[2] * *(float *)(v72 + 96);
                v34 = *v32 * *(float *)(v72 + 76) + v32[1] * *(float *)(v72 + 88) + v32[2] * *(float *)(v72 + 100);
                *v30 = *v30 * *(float *)(v72 + 68)
                     + v30[1] * *(float *)(v72 + 80)
                     + v30[2] * *(float *)(v72 + 92)
                     + *(float *)(v72 + 56);
                v30[1] = v33 + *(float *)(v31 + 4);
                v30[2] = v34 + *(float *)(v31 + 8);
                if ( fabs(flt_7C72A8[8 * v77]) == 0.0 )
                  flt_7C72A8[8 * v77] = 0.000015259022;
                v90 = 1.0 / flt_7C72A8[8 * v77];
                v35 = &flt_7C72A0[8 * v77];
                v36 = flt_5B0950 * v90;
                v37 = flt_5B0954 * v90 * v35[1];
                v35[3] = v90;
                v38 = *((_DWORD *)v35 + 2);
                v39 = v37 + flt_680F9C;
                *v35 = v36 * *v35 + flt_680F98;
                *((_DWORD *)v35 + 2) = v38;
                v35[1] = v39;
                v40 = &flt_7C72A0[8 * v77];
                v41 = *((_DWORD *)v40 + 3);
                if ( v41 < 0 || v41 >= dword_680F94 )
                {
                  v43 = 16;
                }
                else
                {
                  v42 = *((_DWORD *)v40 + 1);
                  v43 = 0;
                  if ( v42 < 0 || v42 < dword_680F80 )
                  {
                    v43 = 8;
                  }
                  else if ( v42 > dword_680F84 )
                  {
                    v43 = 4;
                  }
                  v44 = *(_DWORD *)v40;
                  if ( *(int *)v40 < 0 || v44 < dword_680F78 )
                  {
                    v43 |= 1u;
                  }
                  else if ( v44 > dword_680F7C )
                  {
                    v43 |= 2u;
                  }
                }
                LOBYTE(flt_7C72A0[8 * v77 + 5]) = v43;
                dword_7C72B0[8 * v77++] = v83;
                ++v81;
                v85 = v85 + v76;
              }
              ++j;
              v86 = v86 + v76;
            }
            v80 = dword_828FD8;
            if ( 192 * v87 * v87 + dword_828FD8 - dword_828FD0 <= dword_828FD4 )
            {
              v91 = 0;
              v79 = v80;
              for ( j = 0; v87 * v87 > j; ++j )
              {
                *(_DWORD *)(v79 + 8) = v79 + 64;
                v92 = *(_DWORD **)(v79 + 8);
                *(_DWORD *)(v79 + 12) = v79 + 96;
                v93 = *(_DWORD **)(v79 + 12);
                *(_DWORD *)(v79 + 16) = v79 + 128;
                v94 = *(_DWORD **)(v79 + 16);
                qmemcpy(v58, &flt_7C72A0[8 * j], sizeof(v58));
                qmemcpy(v59, &flt_7C60A0[8 * j], sizeof(v59));
                qmemcpy(v60, &flt_7C60A0[8 * j], sizeof(v60));
                v60[0] = v60[0] + 1.0;
                v60[1] = v60[1] + 1.0;
                if ( v60[3] < 0.0 || SLODWORD(v60[3]) >= dword_680F94 )
                {
                  v45 = 16;
                }
                else
                {
                  v45 = 0;
                  if ( v60[1] < 0.0 || SLODWORD(v60[1]) < dword_680F80 )
                  {
                    v45 = 8;
                  }
                  else if ( SLODWORD(v60[1]) > dword_680F84 )
                  {
                    v45 = 4;
                  }
                  if ( v60[0] < 0.0 || SLODWORD(v60[0]) < dword_680F78 )
                  {
                    v45 |= 1u;
                  }
                  else if ( SLODWORD(v60[0]) > dword_680F7C )
                  {
                    v45 |= 2u;
                  }
                }
                LOBYTE(v60[5]) = v45;
                if ( ((unsigned __int8)v45 & (unsigned __int8)(v59[20] & v58[20])) == 0 )
                {
                  *(_WORD *)(v79 + 4) = 1;
                  *(_WORD *)(v79 + 6) = 9;
                  *(_DWORD *)(v79 + 24) = 0;
                  qmemcpy(v92, v58, 32);
                  v92[4] = v74;
                  qmemcpy(v93, v59, 32);
                  v93[4] = v74;
                  qmemcpy(v94, v60, 32);
                  v94[4] = v83;
                  if ( LODWORD(v71) == 0 )
                    LODWORD(v71) = v79;
                  if ( HIDWORD(v71) != 0 )
                    *(_DWORD *)HIDWORD(v71) = v79;
                  HIDWORD(v71) = v79;
                  v79 += 192;
                  ++v91;
                }
              }
              if ( v91 != 0 )
              {
                v80 = dword_828FD8;
                v46 = dword_828FD8 + 192 * v91;
                dword_828FD8 = v46 + 31;
                LOBYTE(dword_828FD8) = (v46 + 31) & 0xE0;
                if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
                  sub_4010E0(aRenderGettmRam_1);
                v70 = v71;
                sub_510B20(LODWORD(v71), HIDWORD(v71));
              }
            }
          }
          result = i;
        }
      }
      if ( dword_7C4CF8 != 0 && dword_7C8ABC != 0 )
      {
        for ( j = 0; j < 30; ++j )
        {
          if ( dword_7C5AE8[11 * j] != 0 )
          {
            v47 = (float *)&dword_7C5AE8[11 * j + 1];
            v48 = *v47 * *(float *)(v72 + 72)
                + *(float *)&dword_7C5AE8[11 * j + 2] * *(float *)(v72 + 84)
                + *(float *)&dword_7C5AE8[11 * j + 3] * *(float *)(v72 + 96);
            v49 = *v47 * *(float *)(v72 + 76)
                + *(float *)&dword_7C5AE8[11 * j + 2] * *(float *)(v72 + 88)
                + *(float *)&dword_7C5AE8[11 * j + 3] * *(float *)(v72 + 100);
            v64 = *v47 * *(float *)(v72 + 68)
                + *(float *)&dword_7C5AE8[11 * j + 2] * *(float *)(v72 + 80)
                + *(float *)&dword_7C5AE8[11 * j + 3] * *(float *)(v72 + 92);
            v65 = v48;
            v66 = v49;
            v50 = (float *)&dword_7C5AE8[11 * j + 4];
            v51 = *v50 * *(float *)(v72 + 72)
                + *(float *)&dword_7C5AE8[11 * j + 5] * *(float *)(v72 + 84)
                + *(float *)&dword_7C5AE8[11 * j + 6] * *(float *)(v72 + 96);
            v52 = *v50 * *(float *)(v72 + 76)
                + *(float *)&dword_7C5AE8[11 * j + 5] * *(float *)(v72 + 88)
                + *(float *)&dword_7C5AE8[11 * j + 6] * *(float *)(v72 + 100);
            v67 = *v50 * *(float *)(v72 + 68)
                + *(float *)&dword_7C5AE8[11 * j + 5] * *(float *)(v72 + 80)
                + *(float *)&dword_7C5AE8[11 * j + 6] * *(float *)(v72 + 92);
            v68 = v51;
            v69 = v52;
            if ( fabs(v66) == 0.0 )
              v66 = 0.000015259022;
            v97 = 1.0 / v66;
            v61[3] = v97;
            v61[0] = flt_5B0950 * v97 * v64 + flt_680F98;
            v61[2] = v66;
            v61[1] = flt_5B0954 * v97 * v65 + flt_680F9C;
            if ( v97 < 0.0 || SLODWORD(v97) >= dword_680F94 )
            {
              v53 = 16;
            }
            else
            {
              v53 = 0;
              if ( v61[1] < 0.0 || SLODWORD(v61[1]) < dword_680F80 )
              {
                v53 = 8;
              }
              else if ( SLODWORD(v61[1]) > dword_680F84 )
              {
                v53 = 4;
              }
              if ( v61[0] < 0.0 || SLODWORD(v61[0]) < dword_680F78 )
              {
                v53 |= 1u;
              }
              else if ( SLODWORD(v61[0]) > dword_680F7C )
              {
                v53 |= 2u;
              }
            }
            LOBYTE(v61[5]) = v53;
            if ( fabs(v69) == 0.0 )
              v69 = 0.000015259022;
            v98 = 1.0 / v69;
            v62[3] = v98;
            v62[0] = flt_5B0950 * v98 * v67 + flt_680F98;
            v62[2] = v69;
            v62[1] = flt_5B0954 * v98 * v68 + flt_680F9C;
            if ( v98 < 0.0 || SLODWORD(v98) >= dword_680F94 )
            {
              v54 = 16;
            }
            else
            {
              v54 = 0;
              if ( v62[1] < 0.0 || SLODWORD(v62[1]) < dword_680F80 )
              {
                v54 = 8;
              }
              else if ( SLODWORD(v62[1]) > dword_680F84 )
              {
                v54 = 4;
              }
              if ( v62[0] < 0.0 || SLODWORD(v62[0]) < dword_680F78 )
              {
                v54 |= 1u;
              }
              else if ( SLODWORD(v62[0]) > dword_680F7C )
              {
                v54 |= 2u;
              }
            }
            LOBYTE(v62[5]) = v54;
            qmemcpy(v63, v61, sizeof(v63));
            v63[0] = v61[0] + 1.0;
            v55 = dword_680F94;
            if ( v61[3] < 0.0 || SLODWORD(v63[3]) >= dword_680F94 )
            {
              v56 = 16;
            }
            else
            {
              v56 = 0;
              if ( v63[1] < 0.0 || SLODWORD(v63[1]) < dword_680F80 )
              {
                v56 = 8;
              }
              else if ( SLODWORD(v63[1]) > dword_680F84 )
              {
                v56 = 4;
              }
              v55 = dword_680F78;
              if ( v63[0] < 0.0 || SLODWORD(v63[0]) < dword_680F78 )
              {
                v56 |= 1u;
              }
              else if ( SLODWORD(v63[0]) > dword_680F7C )
              {
                v56 |= 2u;
              }
            }
            LOBYTE(v63[5]) = v56;
            if ( SLODWORD(v61[2]) <= 1169915904
              && (LOBYTE(v63[5]) & (unsigned __int8)(LOBYTE(v62[5]) & LOBYTE(v61[5]))) == 0
              && sub_510B60(v55, 192) != 0 )
            {
              *(_DWORD *)(v95 + 8) = v95 + 64;
              v99 = *(_DWORD **)(v95 + 8);
              *(_DWORD *)(v95 + 12) = v95 + 96;
              v100 = *(_DWORD **)(v95 + 12);
              *(_DWORD *)(v95 + 16) = v95 + 128;
              v101 = *(_DWORD **)(v95 + 16);
              v102 = -1;
              v103 = 1.0;
              *(_WORD *)(v95 + 4) = 1;
              *(_WORD *)(v95 + 6) = 8;
              *(_DWORD *)(v95 + 24) = 0;
              v103 = (1.0 - v61[2] * flt_599603) * flt_7C5B10[11 * j];
              v57 = (int)(v103 * flt_5995F3);
              if ( v57 >= 0x10000 )
                BYTE1(v57) = -1;
              v102 = ((BYTE1(v57) * (v102 & 0xFF00FF)) >> 8) & 0xFF00FF
                   | (BYTE1(v57) * ((v102 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
              qmemcpy(v99, v61, 32);
              v99[4] = v102;
              qmemcpy(v100, v62, 32);
              v100[4] = 0;
              qmemcpy(v101, v63, 32);
              v101[4] = v102;
            }
          }
          result = j;
        }
      }
    }
  }
  return result;
}
