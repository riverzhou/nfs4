int __usercall sub_510B60@<eax>(_DWORD *a1@<eax>, int a2@<edx>)
{
  int v3; // eax

  v3 = dword_828FD8;
  *a1 = dword_828FD8;
  dword_828FD8 = v3 + a2 + 31;
  LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
  if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
  {
    if ( dword_828FE0 != 0 )
      *(_DWORD *)dword_828FE4 = *a1;
    else
      dword_828FE0 = *a1;
    dword_828FE4 = *a1;
    return 1;
  }
  else
  {
    sub_4010E0(aRenderGettmRam_5);
    return 0;
  }
}
