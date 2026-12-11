int __usercall sub_4AF7A0@<eax>(int a1@<eax>, int a2@<edx>, unsigned __int16 a3@<bx>)
{
  int v4; // ecx
  int v5; // ecx
  int v6; // ecx
  int v7; // eax
  int v8; // ecx
  int v9; // ecx
  int v10; // ecx
  int v11; // ecx
  int v12; // ecx
  int v13; // eax
  int v14; // eax
  int v15; // eax
  int v16; // eax
  int v17; // eax
  int v18; // eax
  int v19; // eax
  int v21; // [esp+8h] [ebp-30h]
  int v22; // [esp+14h] [ebp-24h]
  int i; // [esp+14h] [ebp-24h]
  int v24; // [esp+1Ch] [ebp-1Ch]
  int v26; // [esp+24h] [ebp-14h]
  int v27; // [esp+28h] [ebp-10h]

  v21 = 2;
  v24 = 0;
  v26 = *(_DWORD *)(a1 + 100);
  if ( *(_DWORD *)(a1 + 140) == 0 || *(_DWORD *)(a1 + 100) == 0 )
    return 0;
  sub_4AFED0();
  if ( a3 == 13 )
  {
    if ( sub_4EC990() != 0 )
    {
      dword_7419F8 = v4;
      --*(_WORD *)(a1 + 112);
      sub_4AFED0();
      return 2;
    }
    if ( sub_4EC990() != 0 )
    {
      dword_7419F8 = v5;
      ++*(_WORD *)(a1 + 112);
      sub_4AFED0();
      return 2;
    }
  }
  if ( a3 < 0x4800u )
  {
    if ( a3 < 0xDu )
      return 0;
    if ( a3 > 0xDu )
      return 0;
    v22 = sub_4EC950();
    if ( v22 >= 0
      && *(int *)(a1 + 108) >> 16 > v22
      && v22 < *(_DWORD *)(a1 + 100)
      && v22 + (*(int *)(a1 + 110) >> 16) != *(_DWORD *)(a1 + 104) )
    {
      *(_DWORD *)(a1 + 104) = (*(int *)(a1 + 110) >> 16) + v22;
      if ( *(int *)(a1 + 104) >= 0 )
      {
        if ( *(_DWORD *)(a1 + 100) - 1 >= *(_DWORD *)(a1 + 104) )
          v7 = *(_DWORD *)(a1 + 104);
        else
          v7 = *(_DWORD *)(a1 + 100) - 1;
      }
      else
      {
        v7 = 0;
      }
      *(_DWORD *)(a1 + 104) = v7;
      *(_DWORD *)(a1 + 96) = *(_DWORD *)(a1 + 104);
    }
    if ( dword_72B5B8 != 0 )
    {
      if ( dword_7419FC != *(_DWORD *)(a1 + 104) )
      {
        v6 = 0;
        dword_7419F8 = 0;
      }
      dword_7419FC = *(_DWORD *)(a1 + 104);
      if ( dword_7419F8 != 0 )
      {
        if ( dword_7419F8 + 125 >= dword_9E6D54 )
        {
          dword_7419F8 = 0;
          v24 = 1;
          if ( strcmp_(v6, aGamelist) == 0
            && (strcmp_(v8, aRnetname) == 0 && (v27 = sub_47EE80(v9, aSelect_0)) != 0
             || strcmp_(v9, aRnetmain) == 0 && (v27 = sub_47EE80(v10, aJoin)) != 0
             || strcmp_(v10, aRnetloby) == 0 && (v27 = sub_47EE80(v11, aJoin_0)) != 0
             || strcmp_(v11, aIpx_2) == 0 && (v27 = sub_47EE80(v12, aJoingame_1)) != 0) )
          {
            v21 = (*(int (**)(void))(v27 + 132))();
            for ( i = *(int *)(a2 + 22) >> 16; dword_68DB34[70 * i] != 0; ++i )
            {
              if ( &dword_68DB34[70 * i] == (int *)v27 )
              {
                *(_WORD *)(a2 + 26) = i - *(_WORD *)(a2 + 24);
                return v21;
              }
            }
          }
        }
        else
        {
          dword_7419F8 = dword_9E6D54;
        }
      }
      else
      {
        dword_7419F8 = dword_9E6D54;
      }
    }
  }
  else
  {
    if ( a3 <= 0x4800u )
    {
      if ( (int)--*(_DWORD *)(a1 + 104) >= 0 )
      {
        if ( v26 - 1 >= *(_DWORD *)(a1 + 104) )
          v18 = *(_DWORD *)(a1 + 104);
        else
          v18 = v26 - 1;
      }
      else
      {
        v18 = 0;
      }
      *(_DWORD *)(a1 + 104) = v18;
      if ( *(int *)(a1 + 110) >> 16 > *(_DWORD *)(a1 + 104) )
      {
        --*(_WORD *)(a1 + 114);
        --*(_WORD *)(a1 + 112);
      }
    }
    else if ( a3 < 0x5000u )
    {
      if ( a3 != 18688 )
        return 0;
      *(_DWORD *)(a1 + 104) -= *(int *)(a1 + 108) >> 16;
      if ( *(int *)(a1 + 104) >= 0 )
      {
        if ( v26 - 1 >= *(_DWORD *)(a1 + 104) )
          v13 = *(_DWORD *)(a1 + 104);
        else
          v13 = v26 - 1;
      }
      else
      {
        v13 = 0;
      }
      *(_DWORD *)(a1 + 104) = v13;
      if ( *(int *)(a1 + 110) >> 16 > *(_DWORD *)(a1 + 104) )
      {
        *(_WORD *)(a1 + 112) -= *(_WORD *)(a1 + 110);
        v14 = *(int *)(a1 + 110) >> 16;
        if ( v14 >= 0 )
        {
          if ( v14 > v26 - 1 )
            LOWORD(v14) = v26 - 1;
        }
        else
        {
          LOWORD(v14) = 0;
        }
        *(_WORD *)(a1 + 112) = v14;
        *(_WORD *)(a1 + 114) = *(_WORD *)(a1 + 110) - 1 + *(_WORD *)(a1 + 112);
      }
    }
    else if ( a3 <= 0x5000u )
    {
      if ( (int)++*(_DWORD *)(a1 + 104) >= 0 )
      {
        if ( v26 - 1 >= *(_DWORD *)(a1 + 104) )
          v19 = *(_DWORD *)(a1 + 104);
        else
          v19 = v26 - 1;
      }
      else
      {
        v19 = 0;
      }
      *(_DWORD *)(a1 + 104) = v19;
      if ( *(int *)(a1 + 112) >> 16 < *(_DWORD *)(a1 + 104) )
      {
        ++*(_WORD *)(a1 + 114);
        ++*(_WORD *)(a1 + 112);
      }
    }
    else
    {
      if ( a3 != 20736 )
        return 0;
      *(_DWORD *)(a1 + 104) += *(int *)(a1 + 108) >> 16;
      if ( *(int *)(a1 + 104) >= 0 )
      {
        if ( v26 - 1 >= *(_DWORD *)(a1 + 104) )
          v15 = *(_DWORD *)(a1 + 104);
        else
          v15 = v26 - 1;
      }
      else
      {
        v15 = 0;
      }
      *(_DWORD *)(a1 + 104) = v15;
      if ( *(int *)(a1 + 112) >> 16 < *(_DWORD *)(a1 + 104) )
      {
        *(_WORD *)(a1 + 114) += *(_WORD *)(a1 + 110);
        v16 = *(int *)(a1 + 112) >> 16;
        if ( v16 >= 0 )
        {
          if ( v16 > v26 - 1 )
            LOWORD(v16) = v26 - 1;
        }
        else
        {
          LOWORD(v16) = 0;
        }
        *(_WORD *)(a1 + 114) = v16;
        *(_WORD *)(a1 + 112) = *(_WORD *)(a1 + 114) - (*(_WORD *)(a1 + 110) - 1);
        v17 = *(int *)(a1 + 110) >> 16;
        if ( v17 >= 0 )
        {
          if ( v17 > v26 - 1 )
            LOWORD(v17) = v26 - 1;
        }
        else
        {
          LOWORD(v17) = 0;
        }
        *(_WORD *)(a1 + 112) = v17;
      }
    }
    sub_4EC710();
  }
  if ( v24 == 0 && *(_DWORD *)(a1 + 144) != 0 )
    (*(void (**)(void))(a1 + 144))();
  return v21;
}
