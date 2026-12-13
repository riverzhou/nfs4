BOOL __usercall sub_41DF60@<eax>(int a1@<eax>)
{
  int v2; // edx
  int v3; // edx
  int v4; // [esp+4h] [ebp-4h]

  v4 = *(_DWORD *)(a1 + 248);
  if ( (*(_BYTE *)(a1 + 505) & 2) != 0 )
    return false;
  if ( *(_DWORD *)(a1 + 1476) >= 0xEu )
    return true;
  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v4 + 68) <= *(_DWORD *)(a1 + 1476)
    && *(_DWORD *)(dword_64F1A4 + 84 * v4 + 72) + 7 >= *(_DWORD *)(a1 + 1476) )
  {
    return false;
  }
  v2 = *(_DWORD *)(a1 + 1476) - 1;
  if ( v2 >= 6 - *(_DWORD *)(dword_64F1A4 + 84 * v4 + 68)
    && v2 <= *(_DWORD *)(dword_64F1A4 + 84 * v4 + 72) + 7
    && (unsigned int)v2 < 0xE )
  {
    return false;
  }
  v3 = *(_DWORD *)(a1 + 1476) + 1;
  return v3 < 6 - *(_DWORD *)(dword_64F1A4 + 84 * v4 + 68)
      || v3 > *(_DWORD *)(dword_64F1A4 + 84 * v4 + 72) + 7
      || (unsigned int)v3 >= 0xE;
}
