void __usercall sub_45CF20(float *a1@<eax>)
{
  int v1; // ecx
  float *v2; // eax
  double v3; // st6
  double v4; // st7
  double v5; // st6
  double v6; // st7
  double v7; // st7
  int v8; // ecx
  float *v9; // esi
  float *v10; // esi
  float *v11; // esi
  float *v12; // esi
  float *v13; // esi
  float *v14; // esi
  int v15; // ecx
  float *v16; // esi
  double v17; // st7
  double v18; // st6
  int v19; // ecx
  float v20; // [esp+0h] [ebp-176h]
  float v21; // [esp+4h] [ebp-172h]
  float v22; // [esp+8h] [ebp-16Eh]
  float v23; // [esp+10h] [ebp-166h] BYREF
  int v24; // [esp+14h] [ebp-162h]
  int v25; // [esp+18h] [ebp-15Eh]
  int v26; // [esp+1Ch] [ebp-15Ah]
  int v27; // [esp+20h] [ebp-156h]
  int v28; // [esp+24h] [ebp-152h]
  int v29; // [esp+28h] [ebp-14Eh]
  int v30; // [esp+2Ch] [ebp-14Ah]
  float v31; // [esp+30h] [ebp-146h]
  float v32; // [esp+34h] [ebp-142h]
  int v33; // [esp+38h] [ebp-13Eh]
  float v34; // [esp+3Ch] [ebp-13Ah]
  int v35; // [esp+40h] [ebp-136h]
  int v36; // [esp+44h] [ebp-132h]
  int v37; // [esp+48h] [ebp-12Eh]
  int v38; // [esp+4Ch] [ebp-12Ah]
  int v39; // [esp+50h] [ebp-126h]
  float v40; // [esp+54h] [ebp-122h]
  float v41; // [esp+58h] [ebp-11Eh]
  int v42; // [esp+5Ch] [ebp-11Ah]
  int v43; // [esp+60h] [ebp-116h]
  int v44; // [esp+64h] [ebp-112h]
  int v45; // [esp+68h] [ebp-10Eh]
  int v46; // [esp+6Ch] [ebp-10Ah]
  int v47[20]; // [esp+B8h] [ebp-BEh] BYREF
  float v48[18]; // [esp+108h] [ebp-6Eh] BYREF
  _DWORD v49[4]; // [esp+150h] [ebp-26h]
  float v50; // [esp+160h] [ebp-16h]
  float v51; // [esp+164h] [ebp-12h]
  float v52; // [esp+168h] [ebp-Eh]
  float v53[3]; // [esp+16Ch] [ebp-Ah] BYREF
  float v54; // [esp+178h] [ebp+2h] BYREF
  float v55; // [esp+17Ch] [ebp+6h]
  float v56; // [esp+180h] [ebp+Ah]
  float v57; // [esp+184h] [ebp+Eh] BYREF
  float v58; // [esp+188h] [ebp+12h]
  float v59; // [esp+18Ch] [ebp+16h]
  float v60; // [esp+190h] [ebp+1Ah]
  float v61; // [esp+194h] [ebp+1Eh]
  float v62; // [esp+198h] [ebp+22h]
  float v63; // [esp+19Ch] [ebp+26h]
  float v64; // [esp+1A0h] [ebp+2Ah]
  float v65; // [esp+1A4h] [ebp+2Eh]
  float v66[2]; // [esp+1A8h] [ebp+32h] BYREF
  float v67; // [esp+1B0h] [ebp+3Ah]
  int v68; // [esp+1B4h] [ebp+3Eh]
  int v69; // [esp+1B8h] [ebp+42h]
  int v70; // [esp+1BCh] [ebp+46h]
  float v71; // [esp+1C0h] [ebp+4Ah] BYREF
  float v72; // [esp+1C4h] [ebp+4Eh]
  float v73; // [esp+1C8h] [ebp+52h]
  float *v74; // [esp+1CCh] [ebp+56h]
  int v75; // [esp+1D0h] [ebp+5Ah]
  int v76; // [esp+1D4h] [ebp+5Eh]
  int v77; // [esp+1D8h] [ebp+62h]
  int v78; // [esp+1DCh] [ebp+66h] BYREF
  int v79; // [esp+1E0h] [ebp+6Ah]
  int i; // [esp+1E4h] [ebp+6Eh]
  float v81; // [esp+1E8h] [ebp+72h]
  float v82; // [esp+1ECh] [ebp+76h]
  int v83; // [esp+1F0h] [ebp+7Ah]
  float v84; // [esp+1F4h] [ebp+7Eh]

  v74 = a1;
  v76 = 0;
  v57 = unk_6816DC;
  v58 = unk_6816E0;
  v59 = unk_6816E4;
  v77 = 8;
  qmemcpy(&v48[9], a1 + 13, 0x24u);
  v78 = 0;
  v60 = v74[5] * flt_593925 + v74[2];
  v61 = v74[6] * flt_593925 + v74[3];
  v62 = v74[7] * flt_593925 + v74[4];
  v22 = a1[24] * flt_593925;
  v21 = a1[23] * flt_593925;
  v20 = flt_593925 * a1[22];
  if ( sub_4F6DD0(v20, v21, v22, (int)&v78) != 0 )
    sub_54B9E0(v1, v48);
  if ( *((_WORD *)v74 + 210) != 0 || fabs(v74[32]) <= flt_593929 )
  {
    sub_45DC20(v1, &v23);
    v77 = 14;
    v75 = 0;
  }
  else
  {
    v23 = -v74[36];
    v24 = 0;
    v25 = *((_DWORD *)v74 + 38);
    v26 = *((_DWORD *)v74 + 36);
    v27 = 0;
    v28 = *((_DWORD *)v74 + 38);
    v29 = *((_DWORD *)v74 + 36);
    v30 = 0;
    v31 = -v74[38];
    v32 = -v74[36];
    v33 = 0;
    v34 = -v74[38];
    v35 = 0;
    v36 = 0;
    v37 = *((_DWORD *)v74 + 38);
    v38 = 0;
    v39 = 0;
    v40 = -v74[38];
    v41 = -v74[36];
    v42 = 0;
    v43 = 0;
    v44 = *((_DWORD *)v74 + 36);
    v45 = 0;
    v46 = 0;
    v77 = 8;
    v75 = 0;
  }
  while ( v75 < v77 )
  {
    qmemcpy(v47, v74 + 62, sizeof(v47));
    v76 = 0;
    v2 = &v23 + 3 * v75;
    v3 = *v2 * v48[10] + v2[1] * v48[13] + v2[2] * v48[16];
    v4 = *v2 * v48[11] + v2[1] * v48[14] + v2[2] * v48[17];
    v66[0] = *v2 * v48[9] + v2[1] * v48[12] + v2[2] * v48[15] + v60;
    v66[1] = v3 + v61;
    v67 = v4 + v62;
    v5 = *v2 * v74[14] + v2[1] * v74[17] + v2[2] * v74[20];
    v6 = *v2 * v74[15] + v2[1] * v74[18] + v2[2] * v74[21];
    v54 = *v2 * v74[13] + v2[1] * v74[16] + v2[2] * v74[19] + v74[2];
    v55 = v5 + v74[3];
    v7 = v6 + v74[4];
    v56 = v7;
    sub_439FE0((int)v66, (int)v47);
    if ( sub_45CDE0((int)v74, v47) != 0 )
    {
      v79 = sub_4393E0(v66, (int)(v74 + 62), (int)v47);
      v49[0] = unk_5B098C;
      v49[1] = unk_5B0990;
      v49[2] = unk_5B0994;
      v49[3] = unk_5B0998;
      v59 = 0.0;
      v58 = 0.0;
      v57 = 0.0;
      if ( v79 != 0 )
      {
        v81 = 0.0;
        for ( i = 0; i < 4; ++i )
        {
          if ( (v79 & v49[i]) != 0 && *(_BYTE *)(i + *((_DWORD *)v74 + 79) + 4) != 0 )
          {
            sub_45CCF0(v49[i], (int)v53, (float **)v74 + 62);
            v76 |= v49[i];
            v81 = v81 + 1.0;
            v7 = v57 + v53[0];
            v59 = v59 + v53[2];
            v58 = v58 + v53[1];
            v57 = v7;
          }
        }
        if ( fabs(v81) != 0.0 )
        {
          if ( v81 != 1.0 )
          {
            v57 = v57 / v81;
            v7 = v59 / v81;
            v59 = v7;
          }
          v58 = 0.0;
        }
        else
        {
          v57 = v74[2] - v66[0];
          v7 = v74[4] - v67;
          v59 = v7;
          v58 = 0.0;
          v76 = v79;
        }
      }
    }
    if ( v76 != 0 )
    {
      v82 = 0.0;
      v83 = 0;
      sub_4E9C80();
      if ( 0.0 == v7 )
        return;
      v71 = v54;
      v72 = v55;
      v73 = v56;
      if ( (v76 & 1) != 0 )
      {
        v9 = (v76 & 2) != 0 ? *((float **)v74 + 68) : *((float **)v74 + 67);
        v71 = *v9;
        v10 = v9 + 1;
        v72 = *v10;
        v73 = v10[1];
      }
      else if ( (v76 & 4) != 0 )
      {
        v11 = (v76 & 2) != 0 ? *((float **)v74 + 69) : *((float **)v74 + 70);
        v71 = *v11;
        v12 = v11 + 1;
        v72 = *v12;
        v73 = v12[1];
      }
      else
      {
        v13 = (v76 & 2) != 0 ? *((float **)v74 + 68) : *((float **)v74 + 67);
        v71 = *v13;
        v14 = v13 + 1;
        v72 = *v14;
        v73 = v14[1];
      }
      v72 = v55;
      v84 = sub_4E9830(v8, &v54);
      if ( sub_45BA50((int)v74, &v57, v15, &v71, v84, flt_5B0974) != 0 )
      {
        v16 = (float *)(dword_64F1A4 + 84 * *((_DWORD *)v74 + 62));
        v50 = *v16++;
        v51 = *v16;
        v52 = v16[1];
        v17 = v74[2] - v50;
        v18 = v74[3] - v51;
        v65 = v74[4] - v52;
        v64 = v18;
        v63 = v17;
        v68 = *(_DWORD *)(dword_64F1A4 + 84 * *((_DWORD *)v74 + 62) + 36);
        v69 = *(_DWORD *)(dword_64F1A4 + 84 * *((_DWORD *)v74 + 62) + 40);
        v70 = *(_DWORD *)(dword_64F1A4 + 84 * *((_DWORD *)v74 + 62) + 44);
        v82 = sub_5470C0(
                LODWORD(v23),
                v24,
                v25,
                v26,
                v27,
                v28,
                v29,
                v30,
                LODWORD(v31),
                LODWORD(v32),
                v33,
                LODWORD(v34),
                v35,
                v36,
                v37,
                v38,
                v39,
                LODWORD(v40),
                LODWORD(v41),
                v42,
                v43,
                v44,
                v45,
                v46);
        if ( v82 < 0.0 )
          v83 = *(unsigned __int8 *)(84 * *((_DWORD *)v74 + 62) + dword_64F1A4 + 80);
        else
          v83 = *(unsigned __int8 *)(84 * *((_DWORD *)v74 + 62) + dword_64F1A4 + 81);
        if ( v83 == 0 || v83 >= 8 )
          v83 = 4;
        *((_DWORD *)v74 + 114) = v83 | 0x40000;
        if ( *((_BYTE *)v74 + 6) != 0 )
        {
          if ( ((_BYTE)v74[126] & 2) != 0 )
            sub_40D260((int)v74, (int)&v57, v19);
          if ( ((_BYTE)v74[126] & 4) != 0 )
            sub_4FF350();
        }
        return;
      }
    }
    ++v75;
  }
}
