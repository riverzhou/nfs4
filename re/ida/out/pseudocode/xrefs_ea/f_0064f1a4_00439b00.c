BOOL __usercall sub_439B00@<eax>(int a1@<eax>)
{
  int v1; // eax
  int v2; // edx
  int v3; // eax
  BOOL v6; // [esp+10h] [ebp-18h]
  float v7; // [esp+14h] [ebp-14h]
  int v8; // [esp+18h] [ebp-10h]
  int v9; // [esp+18h] [ebp-10h]
  int v10; // [esp+1Ch] [ebp-Ch]
  int v11; // [esp+20h] [ebp-8h]
  int v12; // [esp+24h] [ebp-4h]

  v8 = sub_43ADC0();
  v10 = 0;
  v12 = sub_43ACF0();
  v7 = sub_5470C0(*(_DWORD *)(a1 + 44), *(_DWORD *)(a1 + 48), *(_DWORD *)(a1 + 52));
  if ( dword_7C4CF0 == 0 && v7 < 0.0 || dword_7C4CF0 != 0 && v7 > 0.0 )
    v10 = 1;
  if ( v10 != 0 )
    v1 = -2;
  else
    v1 = 2;
  v11 = v1;
  v2 = v1 + v8;
  v3 = v1 + v8;
  if ( v11 < 0 )
  {
    if ( v2 < 0 )
      v3 += dword_65A9D0;
  }
  else if ( v2 >= dword_65A9D0 )
  {
    v3 -= dword_65A9D0;
  }
  v9 = v3;
  v6 = sub_4399D0((float *)(a1 + 8), v3);
  if ( !v6 && v12 != 0 )
    return sub_439AB0((float *)(a1 + 8), v9, v12);
  return v6;
}
