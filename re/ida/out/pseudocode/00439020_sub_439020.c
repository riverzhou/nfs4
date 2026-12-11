int __usercall sub_439020@<eax>(_DWORD *a1@<eax>, int a2@<edx>)
{
  int v2; // edx

  *a1 = dword_828FD8;
  v2 = a2 + dword_828FD8;
  dword_828FD8 = v2 + 31;
  LOBYTE(dword_828FD8) = (v2 + 31) & 0xE0;
  if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
    return 1;
  sub_4010E0(aRenderGettmRam);
  return 0;
}
