int __usercall sub_437770@<eax>(float *a1@<eax>, int a2@<edx>, int a3@<ebx>)
{
  BOOL v3; // eax
  int v4; // eax
  int *v5; // eax
  double v6; // st7
  double v7; // st6
  int result; // eax
  int v9; // edx
  int v10; // edx
  double v11; // st7
  double v12; // st6
  int v13; // ebx
  int v14; // esi
  int v15; // edi
  int v16; // eax
  int v17; // eax
  int v18; // eax
  int v19; // eax
  int v20; // eax
  int v21; // eax
  int v22; // eax
  int v23; // eax
  int v24; // eax
  int v25; // eax
  int v26; // eax
  int v27; // eax
  int v28; // eax
  _DWORD *v29; // edi
  float v30; // [esp+0h] [ebp-Eh]
  int v31; // [esp+4h] [ebp-Ah] BYREF
  int v32; // [esp+8h] [ebp-6h] BYREF
  int v33; // [esp+Ch] [ebp-2h] BYREF
  int v34; // [esp+10h] [ebp+2h] BYREF
  int v35; // [esp+14h] [ebp+6h] BYREF
  int v36; // [esp+1Ch] [ebp+Eh] BYREF
  int v37; // [esp+20h] [ebp+12h] BYREF
  int v38; // [esp+24h] [ebp+16h] BYREF
  int v39; // [esp+28h] [ebp+1Ah] BYREF
  int v40; // [esp+2Ch] [ebp+1Eh] BYREF
  int v41; // [esp+34h] [ebp+26h]
  int v42; // [esp+38h] [ebp+2Ah]
  int v43; // [esp+3Ch] [ebp+2Eh]
  BOOL v44; // [esp+40h] [ebp+32h]
  int v45; // [esp+44h] [ebp+36h]
  int j; // [esp+48h] [ebp+3Ah]
  int v47; // [esp+4Ch] [ebp+3Eh]
  int i; // [esp+50h] [ebp+42h]
  int *v49; // [esp+54h] [ebp+46h]
  float v50; // [esp+58h] [ebp+4Ah]
  int v51; // [esp+5Ch] [ebp+4Eh]
  int v52; // [esp+60h] [ebp+52h]
  _DWORD *v53; // [esp+64h] [ebp+56h]
  char *v54; // [esp+68h] [ebp+5Ah]
  int v55; // [esp+6Ch] [ebp+5Eh]
  float *v56; // [esp+70h] [ebp+62h]
  int *v57; // [esp+74h] [ebp+66h]
  float *v58; // [esp+78h] [ebp+6Ah]
  int *v59; // [esp+7Ch] [ebp+6Eh]
  int v60; // [esp+80h] [ebp+72h]
  int v61; // [esp+84h] [ebp+76h]
  int *v62; // [esp+88h] [ebp+7Ah]
  int v63; // [esp+8Ch] [ebp+7Eh]

  v58 = a1;
  v41 = a2;
  v60 = a3;
  v3 = dword_7C4CF8 != 0 && *(_DWORD *)v58 != 1;
  v44 = v3;
  v47 = 0;
  for ( i = 0; i < 6; ++i )
  {
    v4 = i;
    *(&v31 + i) = 0;
    *(&v36 + i) = *(&v31 + v4);
  }
  v55 = 0;
  v43 = 0;
  v42 = 0;
  for ( j = 0; ; ++j )
  {
    result = j;
    if ( j > dword_655B9C )
      break;
    v45 = *(__int16 *)(v41 + 4 * j);
    if ( v45 != -1 )
    {
      v5 = &dword_5E05B4[378 * v45];
      v57 = v5 + 30;
      v6 = v58[4] - *((float *)v5 + 32);
      v7 = v58[2] - *((float *)v5 + 30);
      v50 = v6 * v6 + v7 * v7;
      if ( *(float *)(dword_655B94 + 48) * *(float *)(dword_655B94 + 48) >= v50
        && sub_435280(v58 + 14, &dword_5E05B4[378 * v45 + 33]) == 0 )
      {
        v52 = *(int *)(v41 + 4 * j) >> 16;
        if ( v52 == -1 )
          v52 = sub_433890(v50);
        if ( *(_DWORD *)v58 == 1 )
          v52 = 0;
        v53 = (_DWORD *)((char *)&unk_5AEF48 + 12 * v52);
        v51 = v53[1];
        if ( v45 + 1 <= dword_655B9C )
          v9 = v45 + 1;
        else
          v9 = 0;
        v10 = 24 * v9;
        v56 = (float *)&dword_5E05B4[63 * v10 / 4u + 30];
        v11 = v58[4] - *(float *)&dword_5E05B4[63 * v10 / 4u + 32];
        v12 = v58[2] - *v56;
        v30 = v11 * v11 + v12 * v12;
        v54 = (char *)&unk_5AEF48 + 12 * sub_433890(v30);
        v59 = &dword_5E05B4[378 * v45];
        v61 = v59[*v53 + 23];
        v63 = dword_828FD8;
        v13 = dword_828FD8 + 32 * v61;
        dword_828FD8 = v13 + 31;
        LOBYTE(dword_828FD8) = (v13 + 31) & 0xE0;
        if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
          sub_4010E0(aRenderGettmRam);
        if ( v63 != 0 )
        {
          v14 = v61;
          v62 = (int *)v59[29];
          v15 = v63;
          sub_454100(v63);
          while ( --v14 != -1 )
          {
            v15 += 32;
            v16 = *v62++;
            *(_DWORD *)(v15 - 16) = v16;
          }
          v17 = sub_434690(v45, v51, &v36, v63, &v31, 0);
          v47 += v17;
          v18 = sub_434690(v45, v51 + 1, &v37, v63, &v32, 0);
          v47 += v18;
          v19 = sub_434690(v45, 7, &v37, v63, &v32, 0);
          v47 += v19;
          v20 = sub_434690(v45, 8, &v39, v63, &v34, 0);
          v47 += v20;
          v21 = sub_434690(v45, 9, &v38, v63, &v33, 0);
          v47 += v21;
          if ( dword_7C4CF8 == 0 && dword_7C4CFC == 0 )
          {
            v22 = sub_434690(v45, 10, &v36, v63, &v31, dword_7C4CF8);
            v47 += v22;
          }
          if ( v51 == 4 )
          {
            v23 = sub_434690(v45, 6, &v40, v63, &v35, 128);
            v47 += v23;
          }
          if ( v44 )
          {
            v24 = sub_436430(v58, v61, v63, v45, (int)&v36, (int)&v31, (int)v59, v51);
            v47 += v24;
          }
          v49 = &dword_5E05B4[378 * v45];
          if ( v49[368] != 0 )
            sub_436980();
          v25 = sub_436A20((int)v58, &v37, v45, &v32, v49 + 345, 2);
          v47 += v25;
          v26 = sub_436A20((int)v58, &v39, v45, &v34, v49 + 347, 2);
          v47 += v26;
          v27 = sub_436A20((int)v58, &v38, v45, &v33, v49 + 349, 2);
          v47 += v27;
          if ( dword_7C4CF8 == 0 && dword_7C4CFC == 0 )
          {
            v28 = sub_436A20((int)v58, &v36, v45, &v31, v49 + 351, 2);
            v47 += v28;
          }
          if ( (v52 == 2 || v47 > 400) && dword_8287C8 != 0 )
          {
            sub_435A30(v60, &v36);
            v47 = 0;
          }
        }
      }
    }
  }
  if ( dword_64F194 != 0 )
    result = sub_436A20((int)v58, &v38, 0, &v33, &dword_64F194, dword_64F3C0);
  if ( dword_5E05B0 != 0 )
    result = sub_436A20((int)v58, &v38, 0, &v33, &dword_64F19C, 2);
  for ( i = 0; i < 6; ++i )
  {
    if ( *(&v31 + i) != 0 )
    {
      *(_DWORD *)(v60 + 8 * i) = *(&v31 + i);
      *(_DWORD *)*(&v36 + i) = 0;
      *(_DWORD *)(v60 + 8 * i + 4) = *(&v36 + i);
    }
    else
    {
      v29 = (_DWORD *)(8 * i + v60);
      *v29 = unk_829058;
      v29[1] = unk_82905C;
    }
    result = i;
  }
  return result;
}
