_BYTE *__userpurge sub_5092F0@<eax>(
        float *a1@<eax>,
        int a2@<ecx>,
        float a3,
        int a4,
        char a5,
        int a6,
        int a7,
        int a8,
        int a9,
        int a10,
        char a11,
        int a12,
        int a13,
        float a14,
        float a15,
        float a16,
        int a17,
        int a18,
        int a19,
        int a20,
        int a21)
{
  _BYTE *result; // eax
  int v24; // esi
  double v25; // st7
  double v26; // st6
  double v27; // st6
  double v28; // st7
  double v29; // st7
  float *v30; // esi
  double v31; // st6
  double v32; // st7
  int v33; // ebx
  double v34; // st6
  double v35; // st7
  float v36; // edx
  double v37; // st7
  int *v38; // esi
  int v39; // eax
  int v40; // eax
  char v41; // bl
  int v42; // eax
  float v43; // [esp+0h] [ebp-4Eh]
  float v44[9]; // [esp+4h] [ebp-4Ah] BYREF
  float v45; // [esp+28h] [ebp-26h]
  float v46; // [esp+2Ch] [ebp-22h]
  float v47; // [esp+30h] [ebp-1Eh]
  float v48; // [esp+34h] [ebp-1Ah]
  float v49; // [esp+38h] [ebp-16h]
  float v50; // [esp+3Ch] [ebp-12h]
  __int64 v51; // [esp+40h] [ebp-Eh]
  float *v52; // [esp+48h] [ebp-6h]
  _BYTE *i; // [esp+4Ch] [ebp-2h]
  int v54; // [esp+50h] [ebp+2h]
  int *v55; // [esp+54h] [ebp+6h]
  int v56; // [esp+58h] [ebp+Ah]
  int v57; // [esp+5Ch] [ebp+Eh]
  float *v58; // [esp+60h] [ebp+12h]
  int v59; // [esp+64h] [ebp+16h]
  int v60; // [esp+68h] [ebp+1Ah]
  int j; // [esp+6Ch] [ebp+1Eh]
  int v62; // [esp+70h] [ebp+22h]
  unsigned __int16 *v63; // [esp+74h] [ebp+26h]
  float v64; // [esp+78h] [ebp+2Ah]
  int v65; // [esp+7Ch] [ebp+2Eh]
  float *v66; // [esp+80h] [ebp+32h]

  v52 = a1;
  v54 = 0;
  v55 = &dword_5E05B4[378 * a4];
  v56 = v55[353];
  v57 = v55[26];
  result = (_BYTE *)v55[360];
  v62 = (int)result;
  v51 = qword_829058;
  if ( (a17 & 0x7FFFFFFF) != 0 && (a19 & 0x7FFFFFFF) != 0 )
  {
    __asm { ffree   st }
    __asm { ffree   st }
    sub_546FE0(a2, v44);
    v65 = dword_828FD8;
    v24 = dword_828FD8 + 8 * v57;
    dword_828FD8 = v24 + 31;
    LOBYTE(dword_828FD8) = (v24 + 31) & 0xE0;
    if ( dword_828FD8 - dword_828FD0 <= dword_828FD4
      && (v59 = dword_828FD8,
          dword_828FD8 += v57 + 31,
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0,
          dword_828FD8 - dword_828FD0 <= dword_828FD4) )
    {
      v58 = (float *)v55[28];
      v66 = (float *)v65;
      result = (_BYTE *)v59;
      for ( i = (_BYTE *)v59; --v57 != -1; ++i )
      {
        v25 = *v58 - a14;
        v26 = v58[1] - a15;
        v50 = v58[2] - a16;
        v49 = v26;
        v48 = v25;
        v27 = v48 * v44[1] + v49 * v44[4] + v50 * v44[7];
        v28 = v48 * v44[2] + v49 * v44[5] + v50 * v44[8];
        v48 = v48 * v44[0] + v49 * v44[3] + v50 * v44[6];
        v49 = v27;
        v50 = v28;
        v29 = dbl_59E217;
        *v66 = (v48 + 1.0) * dbl_59E217;
        v66[1] = v29 * (v50 + 1.0);
        *i = 0;
        if ( *v66 >= 0.0 )
        {
          if ( *(int *)v66 > 1065353216 )
            *i |= 4u;
        }
        else
        {
          *i |= 1u;
        }
        if ( v66[1] >= 0.0 )
        {
          if ( *((int *)v66 + 1) > 1065353216 )
            *i |= 8u;
        }
        else
        {
          *i |= 2u;
        }
        v66 += 2;
        v58 += 3;
        result = i;
      }
      while ( --v56 != -1 )
      {
        v63 = (unsigned __int16 *)(13 * *(unsigned __int16 *)(v62 + 10) + v55[15]);
        if ( (*(_BYTE *)(v59 + v63[3])
            & (unsigned __int8)(*(_BYTE *)(v59 + v63[2]) & *(_BYTE *)(v59 + *v63) & *(_BYTE *)(v59 + v63[1]))) == 0
          && *(int *)(v62 + 12) >> 16 >= 0x2000 )
        {
          v60 = dword_828FD8;
          dword_828FD8 += 159;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 <= dword_828FD4
            && (v54 = dword_828FD8,
                dword_828FD8 += 95,
                LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0,
                dword_828FD8 - dword_828FD0 <= dword_828FD4) )
          {
            for ( j = 0; j < 4; ++j )
            {
              v30 = (float *)(12 * v63[j] + v55[28]);
              v45 = *v30++;
              v46 = *v30;
              v47 = v30[1];
              v46 = v46 + flt_5BEE58;
              v31 = v45 * v52[18] + v46 * v52[21] + v47 * v52[24];
              v32 = v45 * v52[19] + v46 * v52[22] + v47 * v52[25];
              v45 = v45 * v52[17] + v46 * v52[20] + v47 * v52[23] + v52[14];
              v46 = v31 + v52[15];
              v47 = v32 + v52[16];
              if ( fabs(v47) == 0.0 )
                v47 = 0.000015259022;
              v64 = 1.0 / v47;
              v33 = 32 * j + v60;
              v34 = flt_5B0950 * v64;
              v35 = flt_5B0954 * v64 * v46;
              *(float *)(v33 + 12) = v64;
              v36 = v47;
              v37 = v35 + flt_680F9C;
              *(float *)v33 = v34 * v45 + flt_680F98;
              *(float *)(v33 + 8) = v36;
              *(float *)(v33 + 4) = v37;
              v38 = (int *)(32 * j + v60);
              v39 = v38[3];
              if ( v39 < 0 || v39 >= dword_680F94 )
              {
                v41 = 16;
              }
              else
              {
                v40 = v38[1];
                v41 = 0;
                if ( v40 < 0 || v40 < dword_680F80 )
                {
                  v41 = 8;
                }
                else if ( v40 > dword_680F84 )
                {
                  v41 = 4;
                }
                v42 = *v38;
                if ( *v38 < 0 || v42 < dword_680F78 )
                {
                  v41 |= 1u;
                }
                else if ( v42 > dword_680F7C )
                {
                  v41 |= 2u;
                }
              }
              *(_BYTE *)(v60 + 32 * j + 20) = v41;
              *(_DWORD *)(v60 + 32 * j + 24) = *(_DWORD *)(8 * v63[j] + v65);
              *(_DWORD *)(v60 + 32 * j + 28) = *(_DWORD *)(8 * v63[j] + v65 + 4);
            }
            if ( (*(_BYTE *)(v60 + 116)
                & (unsigned __int8)(*(_BYTE *)(v60 + 84) & *(_BYTE *)(v60 + 52) & *(_BYTE *)(v60 + 20))) == 0 )
            {
              *(_WORD *)(v54 + 4) = 0;
              *(_DWORD *)v54 = 0;
              *(_WORD *)(v54 + 6) = 130;
              *(_DWORD *)(v54 + 8) = v60 + 32;
              *(_DWORD *)(v54 + 12) = v60;
              *(_DWORD *)(v54 + 16) = v60 + 96;
              *(_DWORD *)(v54 + 20) = v60 + 64;
              *(_DWORD *)(v54 + 24) = a21;
              *(_DWORD *)(v60 + 112) = a20;
              *(_DWORD *)(v60 + 80) = *(_DWORD *)(v60 + 112);
              *(_DWORD *)(v60 + 48) = *(_DWORD *)(v60 + 80);
              *(_DWORD *)(v60 + 16) = *(_DWORD *)(v60 + 48);
              if ( (_DWORD)v51 != 0 )
              {
                *(_DWORD *)HIDWORD(v51) = v54;
                HIDWORD(v51) = v54;
              }
              else
              {
                HIDWORD(v51) = v54;
                LODWORD(v51) = v54;
              }
            }
          }
          else
          {
            sub_4010E0(aRenderGettmRam_4);
          }
        }
        result = (_BYTE *)v62;
        v62 += 24;
      }
      if ( (_DWORD)v51 != 0 )
      {
        v43 = a3 - flt_86FA94;
        return (_BYTE *)sub_510D30(v43);
      }
    }
    else
    {
      return (_BYTE *)sub_4010E0(aRenderGettmRam_4);
    }
  }
  return result;
}
