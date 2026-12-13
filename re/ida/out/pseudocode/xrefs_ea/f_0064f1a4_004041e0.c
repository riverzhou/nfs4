BOOL __usercall sub_4041E0@<eax>(int a1@<eax>)
{
  int v2; // [esp+4h] [ebp-4h]

  v2 = *(_DWORD *)(a1 + 248);
  if ( 6 - *(_DWORD *)(dword_64F1A4 + 84 * v2 + 68) > *(_DWORD *)(a1 + 1476)
    || *(_DWORD *)(dword_64F1A4 + 84 * v2 + 72) + 7 < *(_DWORD *)(a1 + 1476) )
  {
    return true;
  }
  return **(_BYTE **)(a1 + 1908) == 5
      && (6 - *(_DWORD *)(dword_64F1A4 + 84 * v2 + 68) > *(_DWORD *)(a1 + 1480)
       || *(_DWORD *)(dword_64F1A4 + 84 * v2 + 72) + 7 < *(_DWORD *)(a1 + 1480)
       || 6 - *(_DWORD *)(dword_64F1A4 + 84 * v2 + 68) > *(_DWORD *)(a1 + 1484)
       || *(_DWORD *)(dword_64F1A4 + 84 * v2 + 72) + 7 < *(_DWORD *)(a1 + 1484)
       || 6 - *(_DWORD *)(dword_64F1A4 + 84 * v2 + 68) == *(_DWORD *)(a1 + 1476)
       || *(_DWORD *)(dword_64F1A4 + 84 * v2 + 72) + 7 == *(_DWORD *)(a1 + 1476));
}
