void __userpurge sub_4E3610(
        float *a1@<eax>,
        float a2,
        float a3,
        float a4,
        int a5,
        int a6,
        float a7,
        float a8,
        float a9,
        float a10,
        float a11)
{
  double v11; // st7
  int v12; // ecx
  int v13; // eax
  int v14; // ecx
  double v15; // st7
  double v16; // st7
  int v17; // ecx
  double v18; // st7
  int v19; // ecx
  double v20; // st7
  int v21; // ecx
  double v22; // st7
  double v23; // st7
  float *v24; // ebx
  float *v25; // eax
  double v26; // st6
  double v27; // st7
  int v28; // edx
  double v29; // st7
  int *v30; // esi
  int v31; // eax
  int v32; // eax
  char v33; // bl
  int v34; // eax
  double v35; // st7
  double v36; // st7
  float *v37; // ebx
  float *v38; // eax
  double v39; // st6
  double v40; // st7
  int v41; // edx
  double v42; // st7
  int *v43; // esi
  int v44; // eax
  int v45; // eax
  char v46; // bl
  int v47; // eax
  float *v48; // eax
  float v49; // eax
  float *v50; // eax
  float v51; // eax
  float *v52; // eax
  float *v53; // eax
  _BYTE v54[832]; // [esp+8h] [ebp-556h] BYREF
  float v55[39]; // [esp+348h] [ebp-216h] BYREF
  float v56[39]; // [esp+3E4h] [ebp-17Ah] BYREF
  float v57[39]; // [esp+480h] [ebp-DEh] BYREF
  float v58; // [esp+51Ch] [ebp-42h] BYREF
  float v59; // [esp+520h] [ebp-3Eh]
  float v60; // [esp+524h] [ebp-3Ah]
  float v61; // [esp+528h] [ebp-36h]
  int v62; // [esp+52Ch] [ebp-32h]
  float v63; // [esp+530h] [ebp-2Eh] BYREF
  int v64; // [esp+534h] [ebp-2Ah]
  int v65; // [esp+538h] [ebp-26h]
  float v66; // [esp+53Ch] [ebp-22h]
  int v67; // [esp+540h] [ebp-1Eh]
  int i; // [esp+544h] [ebp-1Ah]
  float v69; // [esp+548h] [ebp-16h]
  float v70; // [esp+54Ch] [ebp-12h]
  int v71; // [esp+550h] [ebp-Eh]
  float v72; // [esp+554h] [ebp-Ah]
  float v73; // [esp+558h] [ebp-6h] BYREF
  float v74; // [esp+55Ch] [ebp-2h] BYREF
  float *v75; // [esp+560h] [ebp+2h]
  float v76; // [esp+564h] [ebp+6h]
  float v77; // [esp+568h] [ebp+Ah]
  float v78; // [esp+56Ch] [ebp+Eh]
  float v79; // [esp+570h] [ebp+12h]
  float *v80; // [esp+574h] [ebp+16h]
  float *v81; // [esp+578h] [ebp+1Ah]
  void *v82; // [esp+57Ch] [ebp+1Eh]
  void *v83; // [esp+580h] [ebp+22h]
  float v84; // [esp+584h] [ebp+26h]
  float v85; // [esp+588h] [ebp+2Ah]
  float v86; // [esp+58Ch] [ebp+2Eh]
  float v87; // [esp+590h] [ebp+32h]
  float v88; // [esp+594h] [ebp+36h]
  float v89; // [esp+598h] [ebp+3Ah]
  float v90; // [esp+59Ch] [ebp+3Eh]
  float v91; // [esp+5A0h] [ebp+42h]
  int v92; // [esp+5A4h] [ebp+46h]
  unsigned __int8 v93; // [esp+5A8h] [ebp+4Ah]
  unsigned __int8 v94; // [esp+5ACh] [ebp+4Eh]
  unsigned __int8 v95; // [esp+5B0h] [ebp+52h]
  unsigned __int8 v96; // [esp+5B4h] [ebp+56h]

  v75 = a1;
  v67 = 0;
  v62 = 0;
  if ( dword_7C3D44 != 2 && fabs(a7) != 0.0 )
  {
    v58 = v75[2] - a2;
    v59 = v75[3] - a3;
    v60 = v75[4] - a4;
    *(float *)&v71 = sub_547600();
    if ( (v71 & 0x7FFFFFFF) != 0 && v71 <= 1120403456 )
    {
      v58 = v58 / *(float *)&v71;
      v59 = v59 / *(float *)&v71;
      v60 = v60 / *(float *)&v71;
      sub_5470E0(&v63, &v58);
      sub_5470E0(&v73, &v58);
      sub_5470E0(&v74, &v58);
      v72 = flt_599FF7 * (flt_599FFB - v73 * flt_599FF7 - v74 * flt_599FF7);
      v11 = (1.0 - *(float *)&v71 * flt_599FFF) * flt_59A003;
      _CHP(v12);
      v64 = (int)v11;
      if ( (int)v11 > 12 || v64 >= 3 )
      {
        if ( v64 <= 12 )
          v13 = v64;
        else
          v13 = 12;
      }
      else
      {
        v13 = 3;
      }
      v64 = v13;
      v65 = v13 + 1;
      sub_547250(a9, a7);
      v66 = a9 * flt_59A007;
      if ( v66 > 1.0 || (v84 = v66, flt_59A00B <= (double)v66) )
      {
        if ( v66 <= 1.0 )
          v86 = v66;
        else
          v86 = 1.0;
        v85 = v86;
      }
      else
      {
        v85 = 0.050000001;
      }
      v66 = v85;
      if ( 1.0 - v85 < v63 )
      {
        v69 = 1.0 - (v63 - (1.0 - v66)) * (1.0 / v66);
        v92 = HIBYTE(a6);
        v15 = (double)HIBYTE(a6) * v69;
        _CHP(v14);
        v96 = (int)v15;
        v92 = BYTE2(a6);
        v16 = (double)BYTE2(a6) * v69;
        _CHP(v17);
        v95 = (int)v16;
        v92 = BYTE1(a6);
        v18 = (double)BYTE1(a6) * v69;
        _CHP(v19);
        v94 = (int)v18;
        v92 = (unsigned __int8)a6;
        v20 = (double)(unsigned __int8)a6 * v69;
        _CHP(v21);
        v92 = (int)v20;
        v93 = (int)v20;
        a6 = v93 | (v95 << 16) | (v96 << 24) | (v94 << 8);
      }
      v92 = v64;
      v70 = 1.0 / (double)v64;
      i = 0;
      v61 = v72;
      while ( i < v65 )
      {
        v22 = v61;
        sub_5471E0(v61);
        v57[3 * i] = v22 * a9;
        v23 = v61;
        sub_5471C0(v61);
        v57[3 * i + 1] = v23 * a9;
        v57[3 * i++ + 2] = a7;
        v61 = v61 + v70;
      }
      sub_54BB10(v56, v57);
      for ( i = 0; i < v65; ++i )
      {
        v56[3 * i] = v56[3 * i] + a2;
        v56[3 * i + 1] = v56[3 * i + 1] + a3;
        v56[3 * i + 2] = v56[3 * i + 2] + a4;
      }
      sub_54BB10(v55, v56);
      for ( i = 0; i < v65; ++i )
      {
        v55[3 * i] = v75[14] + v55[3 * i];
        v55[3 * i + 1] = v75[15] + v55[3 * i + 1];
        v55[3 * i + 2] = v75[16] + v55[3 * i + 2];
        if ( fabs(v55[3 * i + 2]) == 0.0 )
          v55[3 * i + 2] = 0.000015259022;
        v76 = 1.0 / v55[3 * i + 2];
        v24 = (float *)&v54[32 * i + 416];
        v25 = &v55[3 * i];
        v26 = flt_5B0950 * v76;
        v27 = flt_5B0954 * v76 * v25[1];
        v24[3] = v76;
        v28 = *((_DWORD *)v25 + 2);
        v29 = v27 + flt_680F9C;
        *v24 = v26 * *v25 + flt_680F98;
        *((_DWORD *)v24 + 2) = v28;
        v24[1] = v29;
        v30 = (int *)&v54[32 * i + 416];
        v31 = v30[3];
        if ( v31 < 0 || v31 >= dword_680F94 )
        {
          v33 = 16;
        }
        else
        {
          v32 = v30[1];
          v33 = 0;
          if ( v32 < 0 || v32 < dword_680F80 )
          {
            v33 = 8;
          }
          else if ( v32 > dword_680F84 )
          {
            v33 = 4;
          }
          v34 = *v30;
          if ( *v30 < 0 || v34 < dword_680F78 )
          {
            v33 |= 1u;
          }
          else if ( v34 > dword_680F7C )
          {
            v33 |= 2u;
          }
        }
        v54[32 * i + 436] = v33;
        *(_DWORD *)&v54[32 * i + 432] = 0;
        *(float *)&v54[32 * i + 444] = -a10;
        v92 = v64;
        *(float *)&v54[32 * i + 440] = (double)i / (double)v64;
      }
      i = 0;
      v61 = v72;
      while ( i < v65 )
      {
        v35 = v61;
        sub_5471E0(v61);
        v57[3 * i] = v35 * a8;
        v36 = v61;
        sub_5471C0(v61);
        v57[3 * i + 1] = v36 * a8;
        v57[3 * i++ + 2] = 0.0;
        v61 = v61 + v70;
      }
      sub_54BB10(v56, v57);
      for ( i = 0; i < v65; ++i )
      {
        v56[3 * i] = v56[3 * i] + a2;
        v56[3 * i + 1] = v56[3 * i + 1] + a3;
        v56[3 * i + 2] = v56[3 * i + 2] + a4;
      }
      sub_54BB10(v55, v56);
      for ( i = 0; i < v65; ++i )
      {
        v55[3 * i] = v75[14] + v55[3 * i];
        v55[3 * i + 1] = v75[15] + v55[3 * i + 1];
        v55[3 * i + 2] = v75[16] + v55[3 * i + 2];
        if ( fabs(v55[3 * i + 2]) == 0.0 )
          v55[3 * i + 2] = 0.000015259022;
        v77 = 1.0 / v55[3 * i + 2];
        v37 = (float *)&v54[32 * i];
        v38 = &v55[3 * i];
        v39 = flt_5B0950 * v77;
        v40 = flt_5B0954 * v77 * v38[1];
        v37[3] = v77;
        v41 = *((_DWORD *)v38 + 2);
        v42 = v40 + flt_680F9C;
        *v37 = v39 * *v38 + flt_680F98;
        *((_DWORD *)v37 + 2) = v41;
        v37[1] = v42;
        v43 = (int *)&v54[32 * i];
        v44 = v43[3];
        if ( v44 < 0 || v44 >= dword_680F94 )
        {
          v46 = 16;
        }
        else
        {
          v45 = v43[1];
          v46 = 0;
          if ( v45 < 0 || v45 < dword_680F80 )
          {
            v46 = 8;
          }
          else if ( v45 > dword_680F84 )
          {
            v46 = 4;
          }
          v47 = *v43;
          if ( *v43 < 0 || v47 < dword_680F78 )
          {
            v46 |= 1u;
          }
          else if ( v47 > dword_680F7C )
          {
            v46 |= 2u;
          }
        }
        v54[32 * i + 20] = v46;
        *(_DWORD *)&v54[32 * i + 16] = a6;
        *(float *)&v54[32 * i + 28] = 1.0 - a10;
        v92 = v64;
        *(float *)&v54[32 * i + 24] = (double)i / (double)v64;
      }
      for ( i = 0; i < v64; ++i )
      {
        v67 = dword_828FD8;
        dword_828FD8 += 223;
        LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
        if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
        {
          sub_4010E0(aRenderGettmRam_2);
          return;
        }
        v80 = (float *)(v67 + 64);
        v81 = (float *)(v67 + 96);
        v82 = (void *)(v67 + 128);
        v83 = (void *)(v67 + 160);
        if ( (v54[32 * i + 52] & (unsigned __int8)(v54[32 * i + 20] & v54[32 * i + 468] & v54[32 * i + 436])) != 0 )
        {
          v67 = v62;
        }
        else
        {
          *(_WORD *)(v67 + 4) = 0;
          *(_DWORD *)v67 = v62;
          *(_WORD *)(v67 + 6) = 195;
          *(_DWORD *)(v67 + 24) = &unk_8AA3AC;
          *(_DWORD *)(v67 + 8) = v80;
          *(_DWORD *)(v67 + 12) = v81;
          *(_DWORD *)(v67 + 16) = v82;
          *(_DWORD *)(v67 + 20) = v83;
          qmemcpy(v80, &v54[32 * i + 448], 0x20u);
          qmemcpy(v81, &v54[32 * i + 416], 0x20u);
          qmemcpy(v82, &v54[32 * i], 0x20u);
          qmemcpy(v83, &v54[32 * i + 32], 0x20u);
          if ( *((float *)v82 + 2) <= (double)*((float *)v83 + 2) )
            v48 = (float *)v83;
          else
            v48 = (float *)v82;
          v78 = v48[2];
          if ( v81[2] <= (double)v78 )
          {
            if ( *((float *)v82 + 2) <= (double)*((float *)v83 + 2) )
              v50 = (float *)v83;
            else
              v50 = (float *)v82;
            v91 = v50[2];
            v49 = v91;
          }
          else
          {
            v49 = v81[2];
          }
          v79 = v49;
          if ( v80[2] <= (double)v49 )
          {
            if ( *((float *)v82 + 2) <= (double)*((float *)v83 + 2) )
              v52 = (float *)v83;
            else
              v52 = (float *)v82;
            v88 = v52[2];
            if ( v81[2] <= (double)v88 )
            {
              if ( *((float *)v82 + 2) <= (double)*((float *)v83 + 2) )
                v53 = (float *)v83;
              else
                v53 = (float *)v82;
              v90 = v53[2];
              v51 = v90;
            }
            else
            {
              v51 = v81[2];
            }
            v89 = v51;
          }
          else
          {
            v51 = v80[2];
          }
          v87 = v51;
          *(float *)(v67 + 28) = v51 + a11;
          v62 = v67;
        }
      }
      sub_523340(flt_86FA9C);
    }
  }
}
