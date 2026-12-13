double __usercall sub_440B50@<st0>(int a1@<eax>)
{
  double result; // st7
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // eax
  int v8; // eax
  int v9; // eax
  int v10; // eax
  double v11; // st6
  double v12; // rt0
  double v13; // st6
  float v14; // [esp+0h] [ebp-58h]
  float v15; // [esp+4h] [ebp-54h]
  float v16; // [esp+8h] [ebp-50h]
  float v17; // [esp+Ch] [ebp-4Ch]
  float v18; // [esp+10h] [ebp-48h]
  float v19; // [esp+14h] [ebp-44h]
  float v20; // [esp+18h] [ebp-40h]
  float v21; // [esp+1Ch] [ebp-3Ch]
  float v22; // [esp+20h] [ebp-38h]
  float v23; // [esp+24h] [ebp-34h]
  float v24; // [esp+24h] [ebp-34h]
  int v25; // [esp+28h] [ebp-30h]
  float v26; // [esp+2Ch] [ebp-2Ch]
  int v27; // [esp+34h] [ebp-24h]
  _DWORD *v28; // [esp+38h] [ebp-20h]
  float v29; // [esp+3Ch] [ebp-1Ch]
  float v30; // [esp+3Ch] [ebp-1Ch]
  float *v31; // [esp+40h] [ebp-18h]
  int v32; // [esp+44h] [ebp-14h]
  int i; // [esp+48h] [ebp-10h]
  float v35; // [esp+50h] [ebp-8h]
  int v36; // [esp+54h] [ebp-4h]

  v32 = *(_DWORD *)(a1 + 4);
  if ( *(_BYTE *)(v32 + 6) == 0 )
    return sub_43E5D0(a1);
  if ( dword_7C4CF0 != 0 )
  {
    v31 = (float *)&unk_5B0480;
    v28 = &unk_5B04C0;
    v36 = -1;
  }
  else
  {
    v31 = (float *)&unk_5B0460;
    v28 = &unk_5B04A0;
    v36 = 1;
  }
  v25 = 0;
  if ( dword_853B2C == 0 )
    ++dword_660F80[*(_DWORD *)(a1 + 12)];
  v2 = *(_DWORD *)(a1 + 12);
  if ( dword_660F80[v2] == v28[dword_660F90[v2]] )
  {
    dword_660F80[v2] = 0;
    if ( v36 < 0 )
    {
      v5 = *(_DWORD *)(a1 + 12);
      if ( v36 + dword_660F88[v5] >= 0 )
        v4 = v36 + dword_660F88[v5];
      else
        v4 = dword_65A9D0 + v36 + dword_660F88[v5];
    }
    else
    {
      v3 = *(_DWORD *)(a1 + 12);
      if ( v36 + dword_660F88[v3] < dword_65A9D0 )
        v4 = v36 + dword_660F88[v3];
      else
        v4 = v36 + dword_660F88[v3] - dword_65A9D0;
    }
    dword_660F88[*(_DWORD *)(a1 + 12)] = v4;
    v26 = *(float *)(v32 + 2080);
    v27 = *(_DWORD *)(v32 + 248) - dword_660F88[*(_DWORD *)(a1 + 12)];
    result = v26 - v31[dword_660F90[*(_DWORD *)(a1 + 12)]];
    v23 = result;
    if ( v27 <= 7 && (v27 <= 4 || SLODWORD(v23) >= 1084227584 || (result = 0.0, v23 <= 0.0)) )
    {
      if ( v27 < -6 || v27 < -4 && (result = v23, v23 > (double)flt_592AEA) && (result = 0.0, v23 < 0.0) )
        v25 = -1;
    }
    else
    {
      v25 = 1;
    }
    if ( v25 != 0 )
    {
      for ( i = 0; i != 7; ++i )
      {
        if ( v26 <= (double)v31[i] )
          break;
      }
      dword_660F90[*(_DWORD *)(a1 + 12)] = i;
      result = v26 - v31[dword_660F90[*(_DWORD *)(a1 + 12)]];
      v24 = result;
      if ( sub_511D90() != 0 )
      {
        if ( v25 == 1 )
        {
          if ( SLODWORD(v24) >= 1077936128 )
          {
            if ( SLODWORD(v24) >= 1097859072 )
            {
              v6 = *(_DWORD *)(v32 + 248) + 7;
              if ( v6 >= dword_65A9D0 )
                v6 -= dword_65A9D0;
            }
            else
            {
              v6 = *(_DWORD *)(v32 + 248) + 5;
              if ( v6 >= dword_65A9D0 )
                v6 -= dword_65A9D0;
            }
          }
          else
          {
            v6 = *(_DWORD *)(v32 + 248) + 3;
            if ( v6 >= dword_65A9D0 )
              v6 -= dword_65A9D0;
          }
          dword_660F88[*(_DWORD *)(a1 + 12)] = v6;
        }
        else
        {
          result = v24;
          if ( v24 <= (double)flt_592AEE )
          {
            v7 = *(_DWORD *)(v32 + 248) - 5;
            if ( v7 < 0 )
              v7 += dword_65A9D0;
          }
          else
          {
            v7 = *(_DWORD *)(v32 + 248) - 3;
            if ( v7 < 0 )
              v7 += dword_65A9D0;
          }
          dword_660F88[*(_DWORD *)(a1 + 12)] = v7;
        }
        sub_511DF0();
      }
    }
  }
  if ( sub_511D90() != 0
    && (v25 != 0
     || sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *(_DWORD *)(a1 + 120) + 76)) != 0
     || sub_43E2A0(*(_WORD *)(dword_64F1A4 + 84 * *(_DWORD *)(v32 + 248) + 76)) != 0) )
  {
    sub_512880();
  }
  else
  {
    if ( v36 < 0 )
    {
      v10 = *(_DWORD *)(a1 + 12);
      if ( v36 + dword_660F88[v10] >= 0 )
        v9 = v36 + dword_660F88[v10];
      else
        v9 = dword_65A9D0 + v36 + dword_660F88[v10];
    }
    else
    {
      v8 = *(_DWORD *)(a1 + 12);
      if ( v36 + dword_660F88[v8] < dword_65A9D0 )
        v9 = v36 + dword_660F88[v8];
      else
        v9 = v36 + dword_660F88[v8] - dword_65A9D0;
    }
    sub_440A10(v9);
    sub_440A10(dword_660F88[*(_DWORD *)(a1 + 12)]);
    v17 = (v14 - v20) / (double)(int)v28[dword_660F90[*(_DWORD *)(a1 + 12)]];
    v18 = (v15 - v21) / (double)(int)v28[dword_660F90[*(_DWORD *)(a1 + 12)]];
    v19 = (v16 - v22) / (double)(int)v28[dword_660F90[*(_DWORD *)(a1 + 12)]];
    *(float *)(a1 + 20) = (double)dword_660F80[*(_DWORD *)(a1 + 12)] * v17 + v20;
    *(float *)(a1 + 24) = (double)dword_660F80[*(_DWORD *)(a1 + 12)] * v18 + v21;
    *(float *)(a1 + 28) = (double)dword_660F80[*(_DWORD *)(a1 + 12)] * v19 + v22;
    v11 = *(float *)(*(_DWORD *)(a1 + 4) + 8) - *(float *)(a1 + 20);
    v12 = v11 * v11;
    v13 = *(float *)(*(_DWORD *)(a1 + 4) + 16) - *(float *)(a1 + 28);
    __asm { ffree   st(1) }
    v29 = sqrt(v13 * v13 + v12);
    if ( v29 * flt_592AF2 <= flt_592AF6 )
      v35 = v29 * flt_592AF2;
    else
      v35 = 3.5;
    v30 = flt_592AFA - v35;
    *(float *)(a1 + 24) = *(float *)(a1 + 24) + v30;
  }
  return result;
}
