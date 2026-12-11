int __userpurge sub_434690@<eax>(int a1@<eax>, int a2@<edx>, int *a3@<ecx>, int a4@<ebx>, int *a5, __int16 a6)
{
  BOOL v6; // eax
  char v7; // al
  char v8; // dl
  float *v9; // eax
  int v10; // edi
  int v13; // [esp+0h] [ebp-58h]
  int v14; // [esp+4h] [ebp-54h]
  BOOL v15; // [esp+8h] [ebp-50h]
  int v16; // [esp+Ch] [ebp-4Ch]
  int v17; // [esp+10h] [ebp-48h]
  int v18; // [esp+14h] [ebp-44h]
  int v19; // [esp+18h] [ebp-40h]
  int v20; // [esp+1Ch] [ebp-3Ch]
  int *v21; // [esp+20h] [ebp-38h]
  unsigned __int16 *v22; // [esp+24h] [ebp-34h]
  int v23; // [esp+28h] [ebp-30h]
  int i; // [esp+2Ch] [ebp-2Ch]
  int v25; // [esp+30h] [ebp-28h]
  int v26; // [esp+30h] [ebp-28h]
  float v27; // [esp+38h] [ebp-20h]
  float v28; // [esp+3Ch] [ebp-1Ch]

  v20 = 0;
  v21 = &dword_5E05B4[378 * a1];
  v22 = (unsigned __int16 *)v21[a2 + 11];
  v16 = v21[a2];
  v6 = (dword_8287C0 & 1) != 0 && dword_7C3D58 != 0;
  v15 = v6;
  v25 = dword_828FD8;
  for ( i = 0; i < v16; ++i )
  {
    *(_DWORD *)(v25 + 8) = 32 * v22[1] + a4;
    v17 = *(_DWORD *)(v25 + 8);
    *(_DWORD *)(v25 + 12) = 32 * *v22 + a4;
    v14 = *(_DWORD *)(v25 + 12);
    *(_DWORD *)(v25 + 16) = 32 * v22[3] + a4;
    v18 = *(_DWORD *)(v25 + 16);
    *(_DWORD *)(v25 + 20) = 32 * v22[2] + a4;
    v19 = *(_DWORD *)(v25 + 20);
    if ( *(float *)(v17 + 8) <= (double)*(float *)(dword_655B94 + 44) )
    {
      v7 = *(_BYTE *)(v14 + 20);
      v8 = *(_BYTE *)(v18 + 20);
      if ( (*(_BYTE *)(v19 + 20) & (unsigned __int8)(v8 & v7 & *(_BYTE *)(v17 + 20))) != 0
        || *((char *)v22 + 11) >= 0
        && ((*(_BYTE *)(v19 + 20) | (unsigned __int8)(v8 | *(_BYTE *)(v17 + 20) | v7)) & 0x10) == 0
        && dword_686370 != (*(float *)(v17 + 4) - *(float *)(v14 + 4)) * (*(float *)v18 - *(float *)v14) < (*(float *)(v18 + 4) - *(float *)(v14 + 4)) * (*(float *)v17 - *(float *)v14)
        && dword_686370 != (*(float *)(v17 + 4) - *(float *)(v18 + 4)) * (*(float *)v19 - *(float *)v18) < (*(float *)(v19 + 4) - *(float *)(v18 + 4)) * (*(float *)v17 - *(float *)v18) )
      {
        v22 = (unsigned __int16 *)((char *)v22 + 13);
      }
      else
      {
        *(_DWORD *)v25 = v25 + 64;
        *(_DWORD *)(v25 + 24) = (char *)&unk_64F9D0 + 12 * v22[4];
        v23 = v22[5] & 0x1FC;
        v9 = (float *)off_5B036C;
        *(float *)(v25 + 32) = *((float *)off_5B036C + 2 * v23);
        *(float *)(v25 + 36) = v9[2 * v23 + 1];
        *(float *)(v25 + 40) = v9[2 * v23 + 2];
        *(float *)(v25 + 44) = v9[2 * v23 + 3];
        *(float *)(v25 + 48) = v9[2 * v23 + 4];
        *(float *)(v25 + 52) = v9[2 * v23 + 5];
        *(float *)(v25 + 56) = v9[2 * v23 + 6];
        *(float *)(v25 + 60) = v9[2 * v23 + 7];
        *(_WORD *)(v25 + 6) = 4;
        if ( v23 >= 64 )
          *(_BYTE *)(v25 + 6) |= 0x40u;
        if ( (*((_BYTE *)v22 + 11) & 0x40) != 0 )
          *(_BYTE *)(v25 + 6) |= 8u;
        *(_WORD *)(v25 + 6) |= a6;
        *(_WORD *)(v25 + 4) = 0;
        if ( v15
          && (*(float *)(v17 + 8) + *(float *)(v14 + 8) + *(float *)(v18 + 8) + *(float *)(v19 + 8)) * dbl_59288D < dbl_592895 )
        {
          *(_BYTE *)(v25 + 6) |= 0x10u;
        }
        if ( *((_BYTE *)v22 + 12) != 0 )
        {
          if ( (*((_BYTE *)v22 + 11) & 0x20) != 0 )
          {
            v27 = (double)(dword_853B5C & 0x3FF) * flt_59289D;
            v28 = v27 * 15.0;
            *(float *)(v25 + 36) = *(float *)(v25 + 36) + v28;
            *(float *)(v25 + 44) = *(float *)(v25 + 44) + v28;
            *(float *)(v25 + 52) = *(float *)(v25 + 52) + v28;
            *(float *)(v25 + 60) = *(float *)(v25 + 60) + v28;
            *(_BYTE *)(v25 + 6) |= 0x40u;
          }
          else
          {
            *(_DWORD *)(v25 + 24) = (char *)&unk_64F9D0
                                  + 12 * v22[4]
                                  + 12 * (dword_853B5C / ((int)*((unsigned __int8 *)v22 + 12) >> 3) % (v22[6] & 7));
          }
        }
        if ( (*(_BYTE *)(*(_DWORD *)(v25 + 24) + 8) & 0x40) != 0 )
        {
          *(float *)(v25 + 28) = (*(float *)(v17 + 8) + *(float *)(v14 + 8) + *(float *)(v18 + 8) + *(float *)(v19 + 8))
                               * dbl_59288D;
          if ( (*(_BYTE *)(*(_DWORD *)(v25 + 24) + 8) & 2) != 0 )
          {
            *(_DWORD *)(v17 + 16) = 2139062143;
            *(_DWORD *)(v14 + 16) = 2139062143;
            *(_DWORD *)(v18 + 16) = 2139062143;
            *(_DWORD *)(v19 + 16) = 2139062143;
            *(_BYTE *)(v25 + 6) |= 0x81u;
          }
        }
        ++v20;
        v22 = (unsigned __int16 *)((char *)v22 + 13);
        v25 += 64;
      }
    }
    else
    {
      v22 = (unsigned __int16 *)((char *)v22 + 13);
    }
  }
  v26 = *a3;
  if ( v20 != 0 )
  {
    v13 = dword_828FD8;
    v10 = dword_828FD8 + (v20 << 6);
    dword_828FD8 = v10 + 31;
    LOBYTE(dword_828FD8) = (v10 + 31) & 0xE0;
    if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
      sub_4010E0(aRenderGettmRam);
    if ( v26 != 0 )
      a5 = (int *)v26;
    *a5 = v13;
    v26 = dword_828FD8 - 64;
  }
  *a3 = v26;
  return v20;
}
