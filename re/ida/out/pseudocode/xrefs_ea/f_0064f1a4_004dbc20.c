void __usercall sub_4DBC20(int a1@<eax>, int a2@<edx>, int a3@<ebx>)
{
  int v3; // eax
  float *v4; // edi
  float *v5; // eax
  float *v6; // eax
  float *v7; // edx
  float *v8; // eax
  float *v9; // eax
  float *v10; // edx
  float *v11; // edx
  int v12; // eax
  float v13; // [esp+0h] [ebp-78h] BYREF
  float v14; // [esp+4h] [ebp-74h]
  float v15; // [esp+8h] [ebp-70h]
  float v16; // [esp+Ch] [ebp-6Ch]
  float v17; // [esp+10h] [ebp-68h] BYREF
  float v18; // [esp+14h] [ebp-64h]
  float v19; // [esp+18h] [ebp-60h]
  float v20; // [esp+1Ch] [ebp-5Ch]
  int v21; // [esp+20h] [ebp-58h] BYREF
  float v22; // [esp+24h] [ebp-54h]
  float v23[2]; // [esp+28h] [ebp-50h] BYREF
  float v24[2]; // [esp+30h] [ebp-48h] BYREF
  char *v25; // [esp+38h] [ebp-40h]
  int v26; // [esp+3Ch] [ebp-3Ch]
  int v27; // [esp+40h] [ebp-38h]
  int v28; // [esp+44h] [ebp-34h]
  int v29; // [esp+48h] [ebp-30h]
  int v30; // [esp+4Ch] [ebp-2Ch]
  float v31; // [esp+50h] [ebp-28h]
  float v32; // [esp+54h] [ebp-24h]
  int v33; // [esp+58h] [ebp-20h] BYREF
  float v34; // [esp+5Ch] [ebp-1Ch]
  int v35; // [esp+60h] [ebp-18h]
  float v36; // [esp+64h] [ebp-14h]
  int *v37; // [esp+68h] [ebp-10h]
  int *v38; // [esp+6Ch] [ebp-Ch]
  int v39; // [esp+70h] [ebp-8h]
  float *v40; // [esp+74h] [ebp-4h]

  v26 = a1;
  v27 = a2;
  v28 = a3;
  v29 = *(_DWORD *)(a2 + 1736);
  v30 = dword_87F398[20 * v29];
  v25 = sub_4CEE80(a1);
  if ( a3 != 0 && dword_87F364[20 * *(_DWORD *)(v27 + 1736)] != 0 )
  {
    sub_4DBA60(v26, *(float *)(dword_64F1A4 + 84 * v30), *(float *)(dword_64F1A4 + 84 * v30 + 8), (float *)&v21);
    if ( *((_DWORD *)v25 + 19) != 0 && *((_DWORD *)v25 + 19) != 2 )
    {
      v31 = *(float *)(dword_64F1A4 + 84 * v30 + 36);
      v32 = *(float *)(dword_64F1A4 + 84 * v30 + 44);
    }
    else
    {
      v31 = *(float *)(dword_64F1A4 + 84 * v30 + 36) * flt_81A574
          - *(float *)(dword_64F1A4 + 84 * v30 + 44) * flt_81A570;
      v32 = flt_81A574 * *(float *)(dword_64F1A4 + 84 * v30 + 44)
          + flt_81A570 * *(float *)(dword_64F1A4 + 84 * v30 + 36);
    }
    if ( dword_7C4CF4 != 0 )
      v34 = -1.0;
    else
      v34 = 1.0;
    v17 = v34 * flt_599C67 * v31 + *(float *)&v21;
    v18 = v22 - flt_599C67 * v32;
    if ( dword_7C4CF4 != 0 )
      v36 = -1.0;
    else
      v36 = 1.0;
    v19 = *(float *)&v21 - v36 * flt_599C67 * v31;
    v20 = flt_599C67 * v32 + v22;
    v3 = dword_81A5D0[v26];
    v35 = -13395627;
    v38 = &dword_81156C;
    if ( v3 == 0 )
    {
      v13 = v17;
      v14 = v18;
      v15 = v19;
      v16 = v20;
LABEL_41:
      v11 = (float *)&v38[8 * *v38 + 1];
      *v38 += 2;
      *v11 = v13;
      v11[1] = v14;
      v11[8] = v15;
      v11[9] = v16;
      v12 = v35;
      *((_DWORD *)v11 + 4) = v35;
      *((_DWORD *)v11 + 12) = v12;
      return;
    }
    v4 = (float *)dword_7CBAC4[v26];
    v40 = &v13;
    v39 = 0;
    v33 = 0;
    v37 = &v33;
    if ( (v17 >= (double)v4[1] || v19 >= (double)v4[1])
      && (v17 <= (double)v4[3] || v19 <= (double)v4[3])
      && (v18 >= (double)*v4 || v20 >= (double)*v4)
      && (v18 <= (double)v4[2] || v20 <= (double)v4[2]) )
    {
      if ( v17 < (double)v4[1] || v17 > (double)v4[3] || v18 < (double)*v4 || v18 > (double)v4[2] )
      {
        v23[0] = v17;
        v23[1] = v18;
        v6 = sub_4D0EF0(v23, &v17, 1, v4, v37);
        if ( v6 != nullptr )
        {
          v7 = v40;
          *v40 = *v6;
          v7[1] = v6[1];
        }
        else
        {
          v39 = 1;
        }
      }
      else
      {
        v5 = v40;
        *v40 = v17;
        v5[1] = v18;
      }
      if ( v39 != 0 )
      {
LABEL_40:
        if ( v39 != 0 )
          return;
        goto LABEL_41;
      }
      if ( v19 >= (double)v4[1] && v19 <= (double)v4[3] && v20 >= (double)*v4 && v20 <= (double)v4[2] )
      {
        v8 = v40;
        v40[2] = v19;
        v8[3] = v20;
        goto LABEL_40;
      }
      v24[0] = v19;
      v24[1] = v20;
      v9 = sub_4D0EF0(v24, &v17, 1, v4, v37);
      if ( v9 != nullptr )
      {
        v10 = v40;
        v40[2] = *v9;
        v10[3] = v9[1];
        goto LABEL_40;
      }
    }
    v39 = 1;
    goto LABEL_40;
  }
}
