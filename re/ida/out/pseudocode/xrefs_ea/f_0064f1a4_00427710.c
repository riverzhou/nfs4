int __usercall sub_427710@<eax>(int a1@<eax>, int a2@<ecx>)
{
  int result; // eax
  float v4; // [esp+4h] [ebp-4h]

  if ( (*(_BYTE *)(a1 + 504) & 1) != 0 && *(_DWORD *)(a1 + 684) == 3 || dword_7C4BF4 == 3 && dword_7C4CA0 == 1 )
    goto LABEL_15;
  v4 = sub_5470C0(a2, dword_64F1A4 + 84 * *(_DWORD *)(a1 + 248) + 24);
  if ( dword_7C4CF0 != 0 )
    v4 = -v4;
  if ( v4 >= 0.0 )
  {
LABEL_15:
    *(_DWORD *)(a1 + 2568) = 0;
    return a1;
  }
  else
  {
    result = a1;
    if ( *(_WORD *)(a1 + 420) == 0 )
    {
      result = a1;
      if ( *(_DWORD *)(a1 + 2348) == 0 )
      {
        result = a1;
        if ( (*(_BYTE *)(a1 + 504) & 0x20) == 0 )
        {
          ++*(_DWORD *)(a1 + 2568);
          result = a1;
          if ( *(int *)(a1 + 2568) >= 64 )
          {
            result = a1;
            if ( *(int *)(a1 + 2568) < 148 )
            {
              result = a1;
              if ( (*(_BYTE *)(a1 + 2568) & 0x1F) == 0 )
                return sub_42E170();
            }
          }
        }
      }
    }
  }
  return result;
}
