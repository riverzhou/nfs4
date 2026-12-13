double __usercall sub_41B400@<st0>(int a1@<eax>, int a2@<ecx>, float *a3@<esi>)
{
  int v3; // eax
  int v4; // eax
  int v5; // ecx
  int v6; // eax
  int v7; // eax
  int v8; // esi
  int v9; // eax
  int v10; // eax
  int v11; // esi
  int v12; // eax
  int v13; // esi
  float *v14; // esi
  double v15; // st7
  double result; // st7
  float v17; // [esp+4h] [ebp-50h]
  float v18; // [esp+8h] [ebp-4Ch]
  float v19; // [esp+Ch] [ebp-48h]
  float v20; // [esp+10h] [ebp-44h]
  float v21; // [esp+14h] [ebp-40h]
  float v22; // [esp+18h] [ebp-3Ch]
  float v23; // [esp+1Ch] [ebp-38h]
  float v24; // [esp+1Ch] [ebp-38h]
  float v25; // [esp+20h] [ebp-34h]
  float v26; // [esp+20h] [ebp-34h]
  float v27; // [esp+24h] [ebp-30h]
  float v28; // [esp+24h] [ebp-30h]
  float v29; // [esp+34h] [ebp-20h]
  float v30; // [esp+38h] [ebp-1Ch]
  float v31; // [esp+3Ch] [ebp-18h]
  int v33; // [esp+44h] [ebp-10h]
  int v34; // [esp+44h] [ebp-10h]
  int v35; // [esp+48h] [ebp-Ch]
  int v36; // [esp+4Ch] [ebp-8h]

  if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) != 0) )
    v3 = -1;
  else
    v3 = 1;
  v35 = v3;
  v33 = (int)(*(float *)(a1 + 2072) - sub_41C590(a2, (*(_BYTE *)(a1 + 1450) & 1) != 0));
  if ( v33 <= 0 )
    v4 = -v33;
  else
    v4 = v33;
  v34 = 2 * v4;
  if ( 2 * v4 < 4 )
    v34 = 4;
  v36 = sub_41B2D0(a1);
  if ( *(int *)(a1 + 248) > 0 )
  {
    if ( v36 - *(_DWORD *)(a1 + 248) >= 0 )
    {
      v6 = v36 - *(_DWORD *)(a1 + 248);
    }
    else
    {
      v5 = *(_DWORD *)(a1 + 248);
      v6 = dword_65A9D0 + v36 - v5;
    }
  }
  else if ( v36 - *(_DWORD *)(a1 + 248) < dword_65A9D0 )
  {
    v6 = v36 - *(_DWORD *)(a1 + 248);
  }
  else
  {
    v5 = *(_DWORD *)(a1 + 248);
    v6 = v36 - v5 - dword_65A9D0;
  }
  if ( v6 < v34 )
    goto LABEL_25;
  v7 = v34 * v35;
  if ( v34 * v35 < 0 )
  {
    v11 = v7 + *(_DWORD *)(a1 + 248);
    v12 = v34 * v35;
    if ( v11 >= 0 )
    {
      v10 = *(_DWORD *)(a1 + 248) + v12;
    }
    else
    {
      v5 = *(_DWORD *)(a1 + 248);
      v10 = dword_65A9D0 + v5 + v12;
    }
  }
  else
  {
    v8 = v7 + *(_DWORD *)(a1 + 248);
    v9 = v34 * v35;
    if ( v8 < dword_65A9D0 )
      v10 = *(_DWORD *)(a1 + 248) + v9;
    else
      v10 = *(_DWORD *)(a1 + 248) + v9 - dword_65A9D0;
  }
  while ( 1 )
  {
    v36 = v10;
LABEL_25:
    if ( sub_41C550(v5, (*(_BYTE *)(a1 + 1450) & 1) != 0) != 0 )
      break;
    v13 = v35 + v36;
    v10 = v35 + v36;
    if ( v35 < 0 )
    {
      if ( v13 < 0 )
        v10 += dword_65A9D0;
    }
    else if ( v13 >= dword_65A9D0 )
    {
      v10 -= dword_65A9D0;
    }
  }
  v14 = (float *)(84 * v36 + dword_64F1A4);
  v29 = *v14++;
  v30 = *v14;
  v31 = v14[1];
  v20 = *(float *)(a1 + 164);
  v21 = *(float *)(a1 + 168);
  v22 = *(float *)(a1 + 172);
  v15 = sub_41C590(v5, (*(_BYTE *)(a1 + 1450) & 1) != 0);
  v27 = v22 * v15;
  v25 = v21 * v15;
  v23 = v20 * v15;
  v28 = v31 + v27;
  v26 = v30 + v25;
  v24 = v29 + v23;
  v19 = v28 - *(float *)(a1 + 16);
  v18 = v26 - *(float *)(a1 + 12);
  v17 = v24 - *(float *)(a1 + 8);
  *a3 = v17;
  a3[1] = v18;
  a3[2] = v19;
  __asm { ffree   st }
  return result;
}
