int __userpurge sub_433EA0@<eax>(_DWORD *a1@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>, int *a5, int *a6)
{
  int v6; // eax
  float *v7; // eax
  int v8; // eax
  char v9; // al
  int v10; // eax
  char v11; // al
  int v12; // eax
  char v13; // al
  int v14; // eax
  char v15; // al
  int v16; // eax
  char v17; // al
  int v18; // eax
  char v19; // al
  int v20; // eax
  char v21; // al
  int v22; // eax
  char v23; // al
  int v24; // eax
  char v25; // al
  int v26; // eax
  char v27; // al
  int v28; // eax
  char v29; // al
  int v30; // eax
  char v31; // al
  int v32; // edx
  int v33; // edx
  int v34; // eax
  int v35; // ebx
  int v36; // ecx
  int v37; // esi
  int v40; // [esp+4h] [ebp-70h]
  int v41; // [esp+8h] [ebp-6Ch]
  int v42; // [esp+Ch] [ebp-68h]
  int v43; // [esp+10h] [ebp-64h]
  int v44; // [esp+14h] [ebp-60h]
  int v45; // [esp+14h] [ebp-60h]
  int v46; // [esp+1Ch] [ebp-58h]
  int v47; // [esp+20h] [ebp-54h]
  int v48; // [esp+24h] [ebp-50h]
  int v49; // [esp+28h] [ebp-4Ch]
  int v50; // [esp+2Ch] [ebp-48h]
  int *v51; // [esp+30h] [ebp-44h]
  unsigned __int16 *v52; // [esp+34h] [ebp-40h]
  int v53; // [esp+38h] [ebp-3Ch]
  int v54; // [esp+3Ch] [ebp-38h]
  int v55; // [esp+40h] [ebp-34h]
  int v56; // [esp+48h] [ebp-2Ch]
  int v57; // [esp+4Ch] [ebp-28h]
  int v58; // [esp+50h] [ebp-24h]
  int v59; // [esp+54h] [ebp-20h]
  int v60; // [esp+58h] [ebp-1Ch]
  int v61; // [esp+5Ch] [ebp-18h]
  int v62; // [esp+60h] [ebp-14h]
  int i; // [esp+70h] [ebp-4h]

  v41 = 0;
  v51 = &dword_5E05B4[378 * a2];
  v43 = v51[a4];
  v52 = (unsigned __int16 *)v51[a4 + 11];
  if ( dword_7C3D4C == 1 && dword_8287C8 != 0 )
    v6 = dword_7C3D4C;
  else
    v6 = 0;
  v54 = v6;
  v44 = dword_828FD8;
  if ( dword_828FD8 + 192 * v43 - dword_828FD0 <= dword_828FD4 )
  {
    for ( i = 0; i < v43; ++i )
    {
      v40 = 28 * v52[1] + a3;
      v49 = 28 * *v52 + a3;
      v42 = 28 * v52[3] + a3;
      v50 = 28 * v52[2] + a3;
      v33 = *(_DWORD *)(v40 + 8);
      if ( *(float *)(v33 + 8) <= (double)*(float *)(dword_655B94 + 44) )
      {
        v60 = *(unsigned __int8 *)(v33 + 20);
        v34 = *(_DWORD *)(v49 + 8);
        v35 = *(unsigned __int8 *)(v34 + 20);
        v36 = *(_DWORD *)(v42 + 8);
        v59 = *(unsigned __int8 *)(v36 + 20);
        v56 = *(unsigned __int8 *)(*(_DWORD *)(v50 + 8) + 20);
        if ( (v35 & v60 & v59 & v56) == 0 )
        {
          v62 = *(int *)(v40 + 2) >> 16;
          v57 = *(int *)(v49 + 2) >> 16;
          v61 = *(int *)(v42 + 2) >> 16;
          v58 = *(int *)(v50 + 2) >> 16;
          if ( (v61 & v57 & v62 & v58) == 0 && (((unsigned __int8)(v61 | v57 | v62) | (unsigned __int8)v58) & 0x20) == 0 )
          {
            if ( *((char *)v52 + 11) < 0
              || (((unsigned __int8)v56 | (unsigned __int8)(v59 | v60 | v35)) & 0x10) != 0
              || dword_686370 == (*(float *)(v33 + 4) - *(float *)(v34 + 4)) * (*(float *)v36 - *(float *)v34) < (*(float *)(v36 + 4) - *(float *)(v34 + 4)) * (*(float *)v33 - *(float *)v34)
              || (v7 = *(float **)(v42 + 8),
                  dword_686370 == (*(float *)(*(_DWORD *)(v40 + 8) + 4) - v7[1]) * (**(float **)(v50 + 8) - *v7) < (*(float *)(*(_DWORD *)(v50 + 8) + 4) - v7[1]) * (**(float **)(v40 + 8) - *v7)) )
            {
              if ( (byte_64F9D8[12 * v52[4]] & 4) != 0 || *a1 == 1 || v54 == 0 )
              {
                if ( *(_WORD *)(v40 + 4) == 0 )
                {
                  v8 = *(_DWORD *)(v40 + 8);
                  if ( *(_BYTE *)(v40 + 22) <= *(_BYTE *)(v8 + 18) )
                    v9 = *(_BYTE *)(v8 + 18);
                  else
                    v9 = *(_BYTE *)(v40 + 22);
                  *(_BYTE *)(*(_DWORD *)(v40 + 8) + 18) = v9;
                  v10 = *(_DWORD *)(v40 + 8);
                  if ( *(_BYTE *)(v40 + 21) <= *(_BYTE *)(v10 + 17) )
                    v11 = *(_BYTE *)(v10 + 17);
                  else
                    v11 = *(_BYTE *)(v40 + 21);
                  *(_BYTE *)(*(_DWORD *)(v40 + 8) + 17) = v11;
                  v12 = *(_DWORD *)(v40 + 8);
                  if ( *(_BYTE *)(v40 + 20) <= *(_BYTE *)(v12 + 16) )
                    v13 = *(_BYTE *)(v12 + 16);
                  else
                    v13 = *(_BYTE *)(v40 + 20);
                  *(_BYTE *)(*(_DWORD *)(v40 + 8) + 16) = v13;
                }
                if ( *(_WORD *)(v49 + 4) == 0 )
                {
                  v14 = *(_DWORD *)(v49 + 8);
                  if ( *(_BYTE *)(v49 + 22) <= *(_BYTE *)(v14 + 18) )
                    v15 = *(_BYTE *)(v14 + 18);
                  else
                    v15 = *(_BYTE *)(v49 + 22);
                  *(_BYTE *)(*(_DWORD *)(v49 + 8) + 18) = v15;
                  v16 = *(_DWORD *)(v49 + 8);
                  if ( *(_BYTE *)(v49 + 21) <= *(_BYTE *)(v16 + 17) )
                    v17 = *(_BYTE *)(v16 + 17);
                  else
                    v17 = *(_BYTE *)(v49 + 21);
                  *(_BYTE *)(*(_DWORD *)(v49 + 8) + 17) = v17;
                  v18 = *(_DWORD *)(v49 + 8);
                  if ( *(_BYTE *)(v49 + 20) <= *(_BYTE *)(v18 + 16) )
                    v19 = *(_BYTE *)(v18 + 16);
                  else
                    v19 = *(_BYTE *)(v49 + 20);
                  *(_BYTE *)(*(_DWORD *)(v49 + 8) + 16) = v19;
                }
                if ( *(_WORD *)(v42 + 4) == 0 )
                {
                  v20 = *(_DWORD *)(v42 + 8);
                  if ( *(_BYTE *)(v42 + 22) <= *(_BYTE *)(v20 + 18) )
                    v21 = *(_BYTE *)(v20 + 18);
                  else
                    v21 = *(_BYTE *)(v42 + 22);
                  *(_BYTE *)(*(_DWORD *)(v42 + 8) + 18) = v21;
                  v22 = *(_DWORD *)(v42 + 8);
                  if ( *(_BYTE *)(v42 + 21) <= *(_BYTE *)(v22 + 17) )
                    v23 = *(_BYTE *)(v22 + 17);
                  else
                    v23 = *(_BYTE *)(v42 + 21);
                  *(_BYTE *)(*(_DWORD *)(v42 + 8) + 17) = v23;
                  v24 = *(_DWORD *)(v42 + 8);
                  if ( *(_BYTE *)(v42 + 20) <= *(_BYTE *)(v24 + 16) )
                    v25 = *(_BYTE *)(v24 + 16);
                  else
                    v25 = *(_BYTE *)(v42 + 20);
                  *(_BYTE *)(*(_DWORD *)(v42 + 8) + 16) = v25;
                }
                if ( *(_WORD *)(v50 + 4) == 0 )
                {
                  v26 = *(_DWORD *)(v50 + 8);
                  if ( *(_BYTE *)(v50 + 22) <= *(_BYTE *)(v26 + 18) )
                    v27 = *(_BYTE *)(v26 + 18);
                  else
                    v27 = *(_BYTE *)(v50 + 22);
                  *(_BYTE *)(*(_DWORD *)(v50 + 8) + 18) = v27;
                  v28 = *(_DWORD *)(v50 + 8);
                  if ( *(_BYTE *)(v50 + 21) <= *(_BYTE *)(v28 + 17) )
                    v29 = *(_BYTE *)(v28 + 17);
                  else
                    v29 = *(_BYTE *)(v50 + 21);
                  *(_BYTE *)(*(_DWORD *)(v50 + 8) + 17) = v29;
                  v30 = *(_DWORD *)(v50 + 8);
                  if ( *(_BYTE *)(v50 + 20) <= *(_BYTE *)(v30 + 16) )
                    v31 = *(_BYTE *)(v30 + 16);
                  else
                    v31 = *(_BYTE *)(v50 + 20);
                  *(_BYTE *)(*(_DWORD *)(v50 + 8) + 16) = v31;
                }
              }
              else
              {
                *(_DWORD *)v44 = v44 + 192;
                v32 = dword_64F1B4;
                *(_WORD *)(v44 + 4) = 0;
                *(_DWORD *)(v44 + 24) = v32;
                *(_WORD *)(v44 + 6) = 163;
                *(_DWORD *)(v44 + 8) = v44 + 64;
                v46 = *(_DWORD *)(v44 + 8);
                *(_DWORD *)(v44 + 12) = v44 + 96;
                v55 = *(_DWORD *)(v44 + 12);
                *(_DWORD *)(v44 + 16) = v44 + 128;
                v47 = *(_DWORD *)(v44 + 16);
                *(_DWORD *)(v44 + 20) = v44 + 160;
                v48 = *(_DWORD *)(v44 + 20);
                *(float *)(v46 + 12) = *(float *)v40;
                *(float *)(v46 + 24) = *(float *)(v40 + 12);
                *(float *)(v46 + 28) = *(float *)(v40 + 16);
                *(float *)v46 = **(float **)(v40 + 8);
                *(float *)(v46 + 4) = *(float *)(*(_DWORD *)(v40 + 8) + 4);
                *(float *)(v46 + 8) = *(float *)(*(_DWORD *)(v40 + 8) + 8);
                *(_DWORD *)(v46 + 20) = *(_DWORD *)(*(_DWORD *)(v40 + 8) + 20);
                *(float *)(v55 + 12) = *(float *)v49;
                *(float *)(v55 + 24) = *(float *)(v49 + 12);
                *(float *)(v55 + 28) = *(float *)(v49 + 16);
                *(float *)v55 = **(float **)(v49 + 8);
                *(float *)(v55 + 4) = *(float *)(*(_DWORD *)(v49 + 8) + 4);
                *(float *)(v55 + 8) = *(float *)(*(_DWORD *)(v49 + 8) + 8);
                *(_DWORD *)(v55 + 20) = *(_DWORD *)(*(_DWORD *)(v49 + 8) + 20);
                *(float *)(v47 + 12) = *(float *)v42;
                *(float *)(v47 + 24) = *(float *)(v42 + 12);
                *(float *)(v47 + 28) = *(float *)(v42 + 16);
                *(float *)v47 = **(float **)(v42 + 8);
                *(float *)(v47 + 4) = *(float *)(*(_DWORD *)(v42 + 8) + 4);
                *(float *)(v47 + 8) = *(float *)(*(_DWORD *)(v42 + 8) + 8);
                *(_DWORD *)(v47 + 20) = *(_DWORD *)(*(_DWORD *)(v42 + 8) + 20);
                *(float *)(v48 + 12) = *(float *)v50;
                *(float *)(v48 + 24) = *(float *)(v50 + 12);
                *(float *)(v48 + 28) = *(float *)(v50 + 16);
                *(float *)v48 = **(float **)(v50 + 8);
                *(float *)(v48 + 4) = *(float *)(*(_DWORD *)(v50 + 8) + 4);
                *(float *)(v48 + 8) = *(float *)(*(_DWORD *)(v50 + 8) + 8);
                *(_DWORD *)(v48 + 20) = *(_DWORD *)(*(_DWORD *)(v50 + 8) + 20);
                *(_DWORD *)(v46 + 16) = *(_DWORD *)(v40 + 20);
                *(_DWORD *)(v55 + 16) = *(_DWORD *)(v49 + 20);
                *(_DWORD *)(v47 + 16) = *(_DWORD *)(v42 + 20);
                *(_DWORD *)(v48 + 16) = *(_DWORD *)(v50 + 20);
                ++v41;
                v44 += 192;
              }
            }
          }
        }
      }
      v52 = (unsigned __int16 *)((char *)v52 + 13);
    }
  }
  v45 = *a5;
  if ( v41 != 0 )
  {
    v53 = dword_828FD8;
    v37 = dword_828FD8 + 192 * v41;
    dword_828FD8 = v37 + 31;
    LOBYTE(dword_828FD8) = (v37 + 31) & 0xE0;
    if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
      sub_4010E0(aRenderGettmRam);
    if ( v45 != 0 )
      a6 = (int *)v45;
    *a6 = v53;
    v45 = dword_828FD8 - 192;
  }
  *a5 = v45;
  return v41;
}
