int __usercall sub_410450@<eax>(int a1@<eax>)
{
  int v1; // eax
  int result; // eax

  v1 = 84 * *(_DWORD *)(a1 + 248) + dword_64F1A4;
  if ( 6 - *(_DWORD *)(v1 + 68) == *(_DWORD *)(a1 + 1476)
    || *(_DWORD *)(v1 + 72) + 7 == *(_DWORD *)(a1 + 1476)
    || (*(_BYTE *)(a1 + 1449) & 1) != 0 )
  {
    *(_DWORD *)(a1 + 2052) = 0;
  }
  else
  {
    *(_DWORD *)(a1 + 2052) = 1093664768;
  }
  if ( dword_7C4CF0 != 0 )
    *(_BYTE *)(a1 + 2055) ^= 0x80u;
  result = a1;
  if ( *(_DWORD *)(a1 + 1364) != 0 )
  {
    *(_BYTE *)(a1 + 2055) ^= 0x80u;
    return a1;
  }
  return result;
}
