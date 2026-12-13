int __usercall sub_411B30@<eax>(int result@<eax>, int a2@<ecx>)
{
  int v2; // eax
  int v3; // eax
  int v4; // eax
  int v5; // eax
  int v6; // eax
  int v7; // [esp+0h] [ebp-10h]
  int v8; // [esp+4h] [ebp-Ch]
  int v9; // [esp+8h] [ebp-8h]
  int v10; // [esp+Ch] [ebp-4h]

  v7 = result;
  if ( (*(_BYTE *)(result + 1449) & 2) == 0 && *(int *)(result + 244) > 0 )
  {
    if ( dword_7C4CF0 != ((*(_BYTE *)(result + 1449) & 2) == 0) )
    {
      if ( *(_DWORD *)(result + 248) + 4 < dword_65A9D0 )
      {
        v4 = dword_7C4CF0 != ((*(_BYTE *)(result + 1449) & 2) == 0) ? 4 : -4;
        v3 = *(_DWORD *)(v7 + 248) + v4;
      }
      else
      {
        v2 = dword_7C4CF0 != ((*(_BYTE *)(result + 1449) & 2) == 0) ? 4 : -4;
        a2 = *(_DWORD *)(v7 + 248);
        v3 = a2 + v2 - dword_65A9D0;
      }
    }
    else if ( *(_DWORD *)(result + 248) - 4 >= 0 )
    {
      v6 = dword_7C4CF0 != ((*(_BYTE *)(result + 1449) & 2) == 0) ? 4 : -4;
      v3 = *(_DWORD *)(v7 + 248) + v6;
    }
    else
    {
      v5 = dword_7C4CF0 != ((*(_BYTE *)(result + 1449) & 2) == 0) ? 4 : -4;
      v3 = dword_65A9D0 + *(_DWORD *)(v7 + 248) + v5;
    }
    v10 = v3;
    result = sub_41C550(a2, (*(_BYTE *)(v7 + 1450) & 1) != 0);
    v8 = result;
    if ( result != 0 )
    {
      if ( (*(_BYTE *)(v7 + 504) & 4) == 0 || (*(_BYTE *)(v7 + 505) & 2) != 0 )
      {
        v9 = 10;
        if ( sub_40A140(v7) != 0 )
        {
          if ( dword_5ABC90[8 * *(_DWORD *)(*(_DWORD *)(v7 + 536) + 108)] > 2 )
            v9 = 12;
        }
        else
        {
          v9 = 6;
        }
      }
      else
      {
        while ( 7 - *(_DWORD *)(dword_64F1A4 + 84 * v10 + 68) > v8 || *(_DWORD *)(dword_64F1A4 + 84 * v10 + 72) + 6 < v8 )
        {
          if ( --v8 < 7 )
            ++v8;
        }
        v9 = 2;
      }
      if ( v8 >= *(_DWORD *)(v7 + 1476) )
      {
        if ( *(_DWORD *)(v7 + 1476) == v8 )
        {
          dword_5CCF08 += v9;
          return v9;
        }
        else
        {
          result = *(_DWORD *)(v7 + 1476);
          if ( result < v8 )
          {
            dword_5CCF0C += v9;
            return v9;
          }
        }
      }
      else
      {
        dword_5CCF04 += v9;
        return v9;
      }
    }
  }
  return result;
}
