double __usercall sub_40DD90@<st0>(int a1@<eax>)
{
  int v1; // eax
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax

  if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
  {
    if ( *(_DWORD *)(a1 + 248) + 2 < dword_65A9D0 )
    {
      if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
        v3 = 2;
      else
        v3 = -2;
      v2 = *(_DWORD *)(a1 + 248) + v3;
    }
    else
    {
      if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
        v1 = 2;
      else
        v1 = -2;
      v2 = *(_DWORD *)(a1 + 248) + v1 - dword_65A9D0;
    }
  }
  else if ( *(_DWORD *)(a1 + 248) - 2 >= 0 )
  {
    if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
      v5 = 2;
    else
      v5 = -2;
    v2 = *(_DWORD *)(a1 + 248) + v5;
  }
  else
  {
    if ( dword_7C4CF0 != ((*(_BYTE *)(a1 + 1449) & 2) == 0) )
      v4 = 2;
    else
      v4 = -2;
    v2 = dword_65A9D0 + *(_DWORD *)(a1 + 248) + v4;
  }
  return (float)sub_5470C0(
                  *(_DWORD *)(dword_64F1A4 + 84 * v2 + 36),
                  *(_DWORD *)(dword_64F1A4 + 84 * v2 + 40),
                  *(_DWORD *)(dword_64F1A4 + 84 * v2 + 44));
}
