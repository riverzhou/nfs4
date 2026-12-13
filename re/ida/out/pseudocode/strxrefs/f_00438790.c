int sub_438790()
{
  double v0; // st6
  double v1; // st5
  int result; // eax
  _DWORD *v3; // edi
  int v4; // eax
  int v5; // ecx
  int v6; // ecx
  int v7; // [esp+118h] [ebp-28h]
  int i; // [esp+11Ch] [ebp-24h]
  int v9; // [esp+120h] [ebp-20h]
  _DWORD *v10; // [esp+124h] [ebp-1Ch]
  _DWORD *v11; // [esp+124h] [ebp-1Ch]
  int v12; // [esp+128h] [ebp-18h]
  float v13; // [esp+12Ch] [ebp-14h]
  float v14; // [esp+130h] [ebp-10h]
  int v15; // [esp+134h] [ebp-Ch]

  v12 = sub_54C344();
  v0 = flt_5BCEFC + flt_5BCF00 + flt_5BCF04 + flt_5BCF08;
  v1 = flt_5BCF0C * dbl_592915 + v0;
  v13 = v1;
  v14 = v0 + flt_5BCF0C * dbl_59291D - v1;
  v15 = 0;
  v7 = 0;
  if ( v12 != 0 )
    v14 = v14 / (double)v12;
  if ( dword_7C4CE4 == 9 && dword_7C4CF8 == 0 && dword_7C4CF4 == 0 && sub_4DF6E0() != 0 )
    v7 = 1;
  if ( v7 != 0 )
  {
    v10 = (_DWORD *)sub_54C348();
    if ( v10 != nullptr )
    {
      if ( (dword_8287C0 & 1) != 0 && (unsigned __int8)*v10 == 123 )
        sub_533770();
      else
        v15 = sub_5334F0(3);
    }
  }
  v9 = 7;
  for ( i = 7; ; ++i )
  {
    result = sub_54C344();
    if ( result <= i )
      break;
    sub_4F7340();
    v13 = v13 + v14;
    sub_4E7B80(v13);
    v11 = (_DWORD *)sub_54C348();
    if ( v11 != nullptr )
    {
      if ( sub_54C3A0() != 0 )
      {
        if ( dword_7C4CF4 != 0 )
        {
          if ( ((int (*)(void))strstr_)() != 0 )
            continue;
        }
        else
        {
          if ( ((int (*)(void))strstr_)() != 0 )
            continue;
          if ( v7 != 0 && ((int (*)(void))strstr_)() != 0 )
          {
            v3 = (_DWORD *)((char *)&unk_64F9D0 + 12 * v9);
            *v3++ = unk_64F9DC;
            *v3 = unk_64F9E0;
            v3[1] = unk_64F9E4;
            ++v9;
            continue;
          }
        }
      }
      if ( (dword_8287C0 & 1) != 0 && (unsigned __int8)*v11 == 123 )
      {
        sub_533770();
      }
      else
      {
        if ( (unsigned __int8)*v11 == 125 )
          v4 = sub_5334F0(7);
        else
          v4 = sub_5334F0(3);
        v15 += v4;
      }
      if ( (unsigned __int8)*v11 == 125 )
        byte_64F9D8[12 * v9] |= 0x40u;
      sub_54C355();
      if ( stricmp_(v5, aWind) == 0 )
        byte_64F9D8[12 * v9] |= 0x20u;
      if ( stricmp_(v6, aWin2) == 0 )
        byte_64F9D8[12 * v9] |= 0x80u;
      result = v9++;
      if ( dword_82581C != 0 )
        return result;
    }
  }
  return result;
}
