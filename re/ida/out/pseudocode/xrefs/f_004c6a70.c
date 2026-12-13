_DWORD *__usercall sub_4C6A70@<eax>(_WORD *a1@<eax>, _WORD *a2@<edx>)
{
  _DWORD *v2; // ecx
  float *v3; // esi
  int *v4; // esi
  float v6; // [esp+0h] [ebp-Eh]
  float v7; // [esp+4h] [ebp-Ah]
  float v8; // [esp+8h] [ebp-6h]
  int v9[3]; // [esp+Ch] [ebp-2h] BYREF
  float v10; // [esp+18h] [ebp+Ah]
  float v11; // [esp+1Ch] [ebp+Eh]
  float v12; // [esp+20h] [ebp+12h]
  int v13[3]; // [esp+24h] [ebp+16h] BYREF
  int v14; // [esp+30h] [ebp+22h] BYREF
  int v15; // [esp+34h] [ebp+26h]
  int v16; // [esp+3Ch] [ebp+2Eh] BYREF
  int v17; // [esp+44h] [ebp+36h]
  float v18[3]; // [esp+48h] [ebp+3Ah] BYREF
  int v19; // [esp+54h] [ebp+46h] BYREF
  int v20; // [esp+5Ch] [ebp+4Eh]
  int v21; // [esp+60h] [ebp+52h]
  int v22; // [esp+64h] [ebp+56h]
  int v23; // [esp+68h] [ebp+5Ah]
  int v24; // [esp+6Ch] [ebp+5Eh] BYREF
  int v25; // [esp+70h] [ebp+62h]
  char *v26; // [esp+78h] [ebp+6Ah]
  _WORD *v27; // [esp+7Ch] [ebp+6Eh]
  char *v28; // [esp+80h] [ebp+72h]
  _WORD *v29; // [esp+84h] [ebp+76h]
  int v30; // [esp+88h] [ebp+7Ah]
  int v31; // [esp+8Ch] [ebp+7Eh]

  v27 = a1;
  v29 = a2;
  v30 = (dword_853B5C - (__CFSHL__(dword_853B5C >> 31, 3) + 8 * (dword_853B5C >> 31))) >> 3;
  v26 = sub_4C65E0(v30);
  v28 = sub_4C65E0(v30 + 1);
  if ( v27 != nullptr )
    *v27 = *((_WORD *)v26 + 1);
  if ( v29 != nullptr )
    *v29 = *(_WORD *)v26;
  if ( v26 == v28 )
  {
    v3 = &flt_5C3A30;
  }
  else
  {
    sub_4C6380((int *)v26, v9);
    v31 = v9[0];
    v6 = (double)v9[0] * flt_598E0D;
    sub_4C6380((int *)v26, &v14);
    v31 = v15;
    v7 = (double)v15 * flt_598E0D;
    sub_4C6380((int *)v26, &v16);
    v31 = v17;
    v8 = (double)v17 * flt_598E0D;
    sub_4C6380((int *)v28, v13);
    v31 = v13[0];
    v10 = (double)v13[0] * flt_598E0D;
    sub_4C6380((int *)v28, &v24);
    v31 = v25;
    v11 = (double)v25 * flt_598E0D;
    sub_4C6380((int *)v28, &v19);
    v31 = v20;
    v12 = (double)v20 * flt_598E0D;
    v18[0] = (v10 - v6) * flt_598E11;
    v18[1] = (v11 - v7) * flt_598E11;
    v18[2] = flt_598E11 * (v12 - v8);
    v3 = v18;
  }
  v21 = *(_DWORD *)v3;
  v4 = (int *)(v3 + 1);
  v22 = *v4;
  v23 = v4[1];
  *v2 = v21;
  v2[1] = v22;
  v2[2] = v23;
  return v2;
}
