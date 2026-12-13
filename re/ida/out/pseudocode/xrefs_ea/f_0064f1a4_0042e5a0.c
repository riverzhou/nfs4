char __usercall sub_42E5A0@<al>(int a1@<eax>)
{
  int v2; // [esp+4h] [ebp-10h]
  int v3; // [esp+8h] [ebp-Ch]

  v2 = *(_DWORD *)(a1 + 248);
  v3 = *(_DWORD *)(a1 + 1476);
  if ( dword_7C4CE4 == 12 && v2 >= 652 && v2 <= 696 )
  {
    if ( v3 > 7 )
      return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 83);
    return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 82);
  }
  if ( dword_7C4CE4 == 12 && v2 >= 1229 && v2 <= 1264 || dword_7C4CE4 == 16 && v2 >= 1339 && v2 <= 1371 )
  {
    if ( v3 > 5 )
      return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 83);
    return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 82);
  }
  if ( *(_BYTE *)(dword_64F1A4 + 84 * v2 + 82) > *(_BYTE *)(dword_64F1A4 + 84 * v2 + 83) )
    return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 82);
  return *(_BYTE *)(dword_64F1A4 + 84 * v2 + 83);
}
