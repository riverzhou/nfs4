int __usercall sub_41CDC0@<eax>(int a1@<eax>, int a2@<edx>)
{
  _DWORD v3[2]; // [esp+0h] [ebp-1Ch] BYREF
  _DWORD v4[2]; // [esp+8h] [ebp-14h] BYREF
  int v5; // [esp+10h] [ebp-Ch]
  int i; // [esp+14h] [ebp-8h]
  int v7; // [esp+18h] [ebp-4h]

  v7 = a1;
  v5 = a2;
  v4[0] = unk_5ADCD8;
  v4[1] = unk_5ADCDC;
  v3[0] = unk_5ADCE0;
  v3[1] = unk_5ADCE4;
  for ( i = 0; i < 7; ++i )
  {
    *((_BYTE *)v4 + i) = 45;
    if ( sub_41CC00(v7, i) != 0 )
    {
      if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68) == i || *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 7 == i )
        *((_BYTE *)v4 + i) = 83;
      if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68) > i || *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 7 < i )
        *((_BYTE *)v4 + i) = 79;
      if ( 7 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68) <= i && *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 6 >= i )
        *((_BYTE *)v4 + i) = 80;
    }
    *((_BYTE *)v3 + i) = 45;
    if ( sub_41CC00(v7, i + 7) != 0 )
    {
      if ( i + 7 == 6 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68)
        || i + 7 == *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 7 )
      {
        *((_BYTE *)v3 + i) = 83;
      }
      if ( i + 7 < 6 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68) || i + 7 > *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 7 )
        *((_BYTE *)v3 + i) = 79;
      if ( i + 7 >= 7 - *(_DWORD *)(dword_64F1A4 + 84 * v7 + 68)
        && i + 7 <= *(_DWORD *)(dword_64F1A4 + 84 * v7 + 72) + 6 )
      {
        *((_BYTE *)v3 + i) = 80;
      }
    }
  }
  return sprintf_(v5, "%s %s", (const char *)v4, (const char *)v3);
}
