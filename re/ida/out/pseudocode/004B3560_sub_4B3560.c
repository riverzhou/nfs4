float *__stdcall sub_4B3560(float a1, float a2, float a3, int a4, float a5)
{
  char v5; // bl
  int v6; // eax
  int v7; // eax
  char v8; // bl
  int v9; // eax
  int v10; // eax
  int v11; // eax
  char v12; // bl
  int v13; // eax
  int v14; // eax
  int v15; // eax
  char v16; // bl
  int v17; // eax
  int v18; // eax
  int v19; // eax
  char v20; // bl
  int v21; // eax
  _BYTE v23[32]; // [esp+4h] [ebp-4Ch]
  float *v24; // [esp+24h] [ebp-2Ch]
  int v25; // [esp+28h] [ebp-28h]
  float v26; // [esp+2Ch] [ebp-24h]
  float v27; // [esp+30h] [ebp-20h]
  int *v28; // [esp+34h] [ebp-1Ch]
  int *v29; // [esp+38h] [ebp-18h]
  int *v30; // [esp+3Ch] [ebp-14h]
  int *v31; // [esp+40h] [ebp-10h]
  float v32; // [esp+44h] [ebp-Ch]
  float v33; // [esp+48h] [ebp-8h]
  float v34; // [esp+4Ch] [ebp-4h]
  float v35; // [esp+4Ch] [ebp-4h]

  if ( dword_741BBC == 0 || a5 <= 0.0 || a3 <= 0.0 )
    return nullptr;
  if ( fabs(a3) == 0.0 )
    a3 = 0.000015259022;
  *(float *)&v25 = 1.0 / a3;
  *(_DWORD *)&v23[12] = v25;
  *(float *)v23 = flt_5B0950 * *(float *)&v25 * a1 + flt_680F98;
  *(float *)&v23[8] = a3;
  *(float *)&v23[4] = flt_5B0954 * *(float *)&v25 * a2 + flt_680F9C;
  if ( v25 < 0 || v25 >= dword_680F94 )
  {
    v5 = 16;
  }
  else
  {
    v5 = 0;
    if ( *(int *)&v23[4] < 0 || *(int *)&v23[4] < dword_680F80 )
    {
      v5 = 8;
    }
    else if ( *(int *)&v23[4] > dword_680F84 )
    {
      v5 = 4;
    }
    if ( *(int *)v23 < 0 || *(int *)v23 < dword_680F78 )
    {
      v5 |= 1u;
    }
    else if ( *(int *)v23 > dword_680F7C )
    {
      v5 |= 2u;
    }
  }
  v23[20] = v5;
  if ( v5 != 0 )
    return nullptr;
  *(_DWORD *)&v23[16] = a4;
  v24 = (float *)dword_828FD8;
  dword_828FD8 += 223;
  LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
  if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
  {
    sub_4010E0(aRenderGettmRam_0);
    return nullptr;
  }
  v26 = flt_5B0950 * *(float *)&v25 * a5;
  v27 = flt_5B0954 * *(float *)&v25 * a5;
  v28 = (int *)(v24 + 16);
  v29 = (int *)(v24 + 24);
  v30 = (int *)(v24 + 32);
  v31 = (int *)(v24 + 40);
  v34 = a1 / a3;
  v35 = (v34 + 1.0) * flt_598772;
  *((_WORD *)v24 + 2) = 0;
  *v24 = 0.0;
  *((_WORD *)v24 + 3) = 1;
  *((_DWORD *)v24 + 6) = &unk_741BB8;
  *((_DWORD *)v24 + 2) = v24 + 16;
  *((_DWORD *)v24 + 3) = v24 + 24;
  *((_DWORD *)v24 + 4) = v24 + 32;
  *((_DWORD *)v24 + 5) = v24 + 40;
  v24[7] = a3;
  qmemcpy(v24 + 40, v23, 32);
  qmemcpy(v24 + 32, v24 + 40, 0x20u);
  qmemcpy(v24 + 24, v24 + 32, 0x20u);
  qmemcpy(v24 + 16, v24 + 24, 0x20u);
  sub_5471C0(v35);
  v32 = v35 * v26;
  sub_5471E0(v35);
  v33 = v35 * v27;
  v24[16] = v24[16] - v32;
  v24[17] = v24[17] + v33;
  v24[24] = v24[24] + v33;
  v24[25] = v24[25] + v32;
  v24[32] = v24[32] + v32;
  v24[33] = v24[33] - v33;
  v24[40] = v24[40] - v33;
  v24[41] = v24[41] - v32;
  v6 = *((_DWORD *)v24 + 19);
  if ( v6 < 0 || v6 >= dword_680F94 )
  {
    v8 = 16;
  }
  else
  {
    v7 = *((_DWORD *)v24 + 17);
    v8 = 0;
    if ( v7 < 0 || v7 < dword_680F80 )
    {
      v8 = 8;
    }
    else if ( v7 > dword_680F84 )
    {
      v8 = 4;
    }
    v9 = *v28;
    if ( *v28 < 0 || v9 < dword_680F78 )
    {
      v8 |= 1u;
    }
    else if ( v9 > dword_680F7C )
    {
      v8 |= 2u;
    }
  }
  *((_BYTE *)v24 + 84) = v8;
  v10 = *((_DWORD *)v24 + 27);
  if ( v10 < 0 || v10 >= dword_680F94 )
  {
    v12 = 16;
  }
  else
  {
    v11 = *((_DWORD *)v24 + 25);
    v12 = 0;
    if ( v11 < 0 || v11 < dword_680F80 )
    {
      v12 = 8;
    }
    else if ( v11 > dword_680F84 )
    {
      v12 = 4;
    }
    v13 = *v29;
    if ( *v29 < 0 || v13 < dword_680F78 )
    {
      v12 |= 1u;
    }
    else if ( v13 > dword_680F7C )
    {
      v12 |= 2u;
    }
  }
  *((_BYTE *)v24 + 116) = v12;
  v14 = *((_DWORD *)v24 + 35);
  if ( v14 < 0 || v14 >= dword_680F94 )
  {
    v16 = 16;
  }
  else
  {
    v15 = *((_DWORD *)v24 + 33);
    v16 = 0;
    if ( v15 < 0 || v15 < dword_680F80 )
    {
      v16 = 8;
    }
    else if ( v15 > dword_680F84 )
    {
      v16 = 4;
    }
    v17 = *v30;
    if ( *v30 < 0 || v17 < dword_680F78 )
    {
      v16 |= 1u;
    }
    else if ( v17 > dword_680F7C )
    {
      v16 |= 2u;
    }
  }
  *((_BYTE *)v24 + 148) = v16;
  v18 = *((_DWORD *)v24 + 43);
  if ( v18 < 0 || v18 >= dword_680F94 )
  {
    v20 = 16;
  }
  else
  {
    v19 = *((_DWORD *)v24 + 41);
    v20 = 0;
    if ( v19 < 0 || v19 < dword_680F80 )
    {
      v20 = 8;
    }
    else if ( v19 > dword_680F84 )
    {
      v20 = 4;
    }
    v21 = *v31;
    if ( *v31 < 0 || v21 < dword_680F78 )
    {
      v20 |= 1u;
    }
    else if ( v21 > dword_680F7C )
    {
      v20 |= 2u;
    }
  }
  *((_BYTE *)v24 + 180) = v20;
  return v24;
}
