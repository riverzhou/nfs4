float *__usercall sub_43B390@<eax>(int a1@<eax>, float *a2@<edx>)
{
  char v2; // al
  _DWORD *v3; // esi
  double v4; // st7
  float v5; // eax
  int v7; // [esp+54h] [ebp-20h]
  float v8; // [esp+58h] [ebp-1Ch]
  float v11; // [esp+64h] [ebp-10h]
  int v12; // [esp+68h] [ebp-Ch]
  float v13; // [esp+6Ch] [ebp-8h]

  v12 = *(_DWORD *)(a1 + 120);
  if ( *(_DWORD *)(a1 + 184) != 0 )
    v2 = *(_BYTE *)(*(_DWORD *)(a1 + 188) + 8);
  else
    v2 = 1;
  v7 = v2 & 0x1F;
  if ( sub_439AB0(a2, v12, a1 + 120) )
  {
    v11 = *(float *)(dword_65A9CC + 4 * v12);
  }
  else if ( dword_7C4D60 <= 0 )
  {
    v11 = 25.0;
  }
  else
  {
    v11 = 125.0;
  }
  if ( *(_DWORD *)(a1 + 184) == 0 || *(_DWORD *)(a1 + 196) != 0 || v7 == 0 || v7 == 14 )
  {
    v4 = *(float *)(dword_64F1A4 + 84 * v12 + 4);
  }
  else
  {
    v3 = *(_DWORD **)(a1 + 140);
    sub_4E9B50(
      *v3,
      v3[1],
      v3[2],
      **(_DWORD **)(a1 + 144),
      *(_DWORD *)(*(_DWORD *)(a1 + 144) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 144) + 8),
      **(_DWORD **)(a1 + 148),
      *(_DWORD *)(*(_DWORD *)(a1 + 148) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 148) + 8),
      **(_DWORD **)(a1 + 152),
      *(_DWORD *)(*(_DWORD *)(a1 + 152) + 4),
      *(_DWORD *)(*(_DWORD *)(a1 + 152) + 8));
    v8 = sub_4E9A50();
    v4 = v8;
  }
  v13 = v4 + v11 + dbl_592A25;
  if ( a2[1] >= (double)v13 )
    v5 = v4 + v11 + dbl_592A25;
  else
    v5 = a2[1];
  a2[1] = v5;
  return a2;
}
